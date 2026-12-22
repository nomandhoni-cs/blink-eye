// Turns the WebGL 2 shaders inside src/components/backgrounds/react-bits/*.tsx
// into SPIR-V that wgpu can load, without editing the shader math.
//
// The React components stay the single source of truth for the GLSL. Only the
// interface is rewritten (GLSL ES 3.00 -> Vulkan GLSL 4.50):
//   * loose uniforms move into one std140 block per stage (offsets are recorded
//     in shaders/manifest.json so Rust can set them by their original names);
//   * combined samplers are split into texture + sampler;
//   * varyings get explicit locations;
//   * gl_Position is flipped vertically and depth remapped from -1..1 to 0..1.
//
// Usage: npm ci && npm run build   (from reminder-gpui/shadergen)

import { createRequire } from "node:module";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const require = createRequire(import.meta.url);
const here = dirname(fileURLToPath(import.meta.url));
const sources = join(here, "../../src/components/backgrounds/react-bits");
const out = join(here, "../shaders");

// program name -> [component file, vertex constant, fragment constant, defines?]
const PROGRAMS = {
  iridescence: ["Iridescence", "VERTEX", "FRAGMENT"],
  galaxy: ["Galaxy", "VERTEX", "FRAGMENT", ["PALETTE"]],
  galaxy_repel: ["Galaxy", "VERTEX", "FRAGMENT", ["PALETTE", "REPEL"]],
  galaxy_warp: ["Galaxy", "VERTEX", "FRAGMENT", ["PALETTE", "WARP"]],
  galaxy_repel_warp: ["Galaxy", "VERTEX", "FRAGMENT", ["PALETTE", "REPEL", "WARP"]],
  floatinglines: ["FloatingLines", "VERTEX", "FRAGMENT"],
  acidsquares: ["AcidSquares", "VERTEX", "FRAGMENT"],
  antigravity: ["Antigravity", "VERTEX", "FRAGMENT"],
  balatro_field: ["Balatro", "VERTEX", "FIELD"],
  balatro_paint: ["Balatro", "VERTEX", "PAINT"],
  balatro_screen: ["Balatro", "VERTEX", "SCREEN"],
  ballpit: ["Ballpit", "VERTEX", "FRAGMENT"],
  crtwarp_content: ["CRTWarp", "VERTEX", "CONTENT"],
  crtwarp_glow: ["CRTWarp", "VERTEX", "GLOW"],
  crtwarp_blur: ["CRTWarp", "VERTEX", "BLUR"],
  crtwarp_display: ["CRTWarp", "VERTEX", "DISPLAY"],
  darkveil_field: ["DarkVeil", "QUAD_VERTEX", "FIELD"],
  darkveil_composite: ["DarkVeil", "QUAD_VERTEX", "COMPOSITE"],
  dither_wave: ["Dither", "VERTEX", "WAVE_FRAGMENT"],
  dither: ["Dither", "VERTEX", "DITHER_FRAGMENT"],
  dotgrid: ["DotGrid", "VERTEX", "FRAGMENT"],
  faultyterminal_cell: ["FaultyTerminal", "VERTEX", "CELL_FRAGMENT"],
  faultyterminal: ["FaultyTerminal", "VERTEX", "MAIN_FRAGMENT"],
  ferrofluid_sim: ["Ferrofluid", "VERTEX", "SIM_FRAGMENT"],
  ferrofluid_bound: ["Ferrofluid", "VERTEX", "BOUND_FRAGMENT"],
  ferrofluid: ["Ferrofluid", "VERTEX", "RENDER_FRAGMENT"],
};

const TYPES = {
  // type: [std140 alignment, size, components, scalar kind]
  float: [4, 4, 1, "f"], int: [4, 4, 1, "i"], uint: [4, 4, 1, "u"], bool: [4, 4, 1, "i"],
  vec2: [8, 8, 2, "f"], vec3: [16, 12, 3, "f"], vec4: [16, 16, 4, "f"],
  ivec2: [8, 8, 2, "i"], mat4: [16, 64, 16, "f"],
};

function templateConstants(file) {
  const text = readFileSync(join(sources, `${file}.tsx`), "utf8");
  const scope = {};
  for (const [, name, value] of text.matchAll(/^const (\w+) = (-?[\d.]+);/gm)) scope[name] = Number(value);
  // FaultyTerminal builds its glyph table in TypeScript with nested templates.
  const font = text.match(/const FONT = (\[[\s\S]*?\n\]);/);
  if (font) {
    const bits = new Function(`return ${font[1]};`)().map((rows) =>
      rows.reduce((value, row, r) => [...row].reduce((v, cell, c) => (cell === "#" ? v + 2 ** (r * 5 + c) : v), value), 0),
    );
    scope.fontArray = `const uint FONT[${bits.length}] = uint[${bits.length}](${bits.map((b) => `${b}u`).join(", ")});`;
  }
  // Shader templates interpolate other constants from the same file.
  const read = (name) => {
    const match = text.match(new RegExp(`const ${name} = (\\/\\*[^*]*\\*\\/\\s*)?(\`(?:\\\\.|[^\`\\\\])*\`)`, "s"));
    if (!match) throw new Error(`${file}: no template constant ${name}`);
    for (;;) {
      try {
        return new Function(...Object.keys(scope), `return ${match[2]};`)(...Object.values(scope));
      } catch (error) {
        const missing = error instanceof ReferenceError && error.message.split(" ")[0];
        if (!missing) throw error;
        scope[missing] = read(missing);
      }
    }
  };
  return read;
}

function layoutBlock(uniforms) {
  let offset = 0;
  return uniforms.map(({ type, name, count }) => {
    const info = TYPES[type];
    if (!info) throw new Error(`unsupported uniform type ${type} ${name}`);
    const [align, size, components, kind] = info;
    const array = count !== null;
    const stride = array ? Math.ceil(size / 16) * 16 : size;
    const base = array ? 16 : align;
    offset = Math.ceil(offset / base) * base;
    const entry = { name, offset, stride, components, kind, count: count ?? 1 };
    offset += array ? stride * count : size;
    return entry;
  });
}

function rewrite(source, stage, varyings, textures, defined) {
  let code = source
    .replace(/\/\*[\s\S]*?\*\//g, "")
    .replace(/\/\/.*$/gm, "")
    .replace(/\bgl_VertexID\b/g, "gl_VertexIndex")
    .replace(/\bgl_InstanceID\b/g, "gl_InstanceIndex")
    .replace(/^\s*#version.*$/m, "")
    .replace(/^\s*precision\s+\w+\s+\w+\s*;/gm, "");

  // Integer #defines are needed to size uniform arrays.
  const defines = Object.fromEntries([...code.matchAll(/^\s*#define\s+(\w+)\s+(\d+)\s*$/gm)].map((m) => [m[1], +m[2]]));

  const uniforms = [];
  const samplers = [];
  code = code.replace(/^[ \t]*uniform\s+(?:(?:lowp|mediump|highp)\s+)?(\w+)\s+([^;]+);/gm, (_, type, list) => {
    for (const part of list.split(",")) {
      const [, name, size] = part.trim().match(/^(\w+)(?:\s*\[\s*(\w+)\s*\])?$/);
      if (type === "sampler2D") samplers.push(name);
      else uniforms.push({ type, name, count: size ? Number(defines[size] ?? size) : null });
    }
    return "";
  });

  let header = `#version 450\n${defined.map((d) => `#define ${d}\n`).join("")}`;
  for (const name of samplers) {
    let slot = textures.findIndex((t) => t === name);
    if (slot < 0) slot = textures.push(name) - 1;
    header += `layout(set = 0, binding = ${2 + slot * 2}) uniform texture2D ${name}_t;\n`;
    header += `layout(set = 0, binding = ${3 + slot * 2}) uniform sampler ${name}_s;\n`;
    header += `#define ${name} sampler2D(${name}_t, ${name}_s)\n`;
  }

  code = code.replace(
    /^[ \t]*(?:layout\s*\(\s*location\s*=\s*(\d+)\s*\)\s*)?(flat\s+)?(in|out)\s+(?:(?:lowp|mediump|highp)\s+)?(\w+)\s+(\w+)\s*;/gm,
    (_, explicit, flat, dir, type, name) => {
      let location = explicit;
      const varying = (stage === "vertex" && dir === "out") || (stage === "fragment" && dir === "in");
      if (varying) {
        if (!(name in varyings)) varyings[name] = Object.keys(varyings).length;
        location = varyings[name];
      }
      return `layout(location = ${location ?? 0}) ${flat ?? ""}${dir} ${type} ${name};`;
    },
  );

  const layout = layoutBlock(uniforms);
  if (uniforms.length) {
    header += `layout(std140, set = 0, binding = ${stage === "vertex" ? 0 : 1}) uniform ${stage}_block {\n`;
    for (const u of uniforms) header += `  ${u.type} ${u.name}${u.count === null ? "" : `[${u.count}]`};\n`;
    header += "};\n";
  }

  code = code.replace(/\bvoid\s+main\s*\(\s*(?:void)?\s*\)/, "void main_()");
  // Rendering upside down makes texel row 0 the bottom row, exactly as in WebGL,
  // so render-to-texture, uploads and gl_FragCoord need no other changes. Only
  // the final readback reverses its rows.
  const epilogue =
    stage === "vertex"
      ? "gl_Position.y = -gl_Position.y; gl_Position.z = (gl_Position.z + gl_Position.w) * 0.5; "
      : "";
  return { glsl: `${header}${code}\nvoid main() { main_(); ${epilogue}}\n`, uniforms: layout };
}

// The package resolves to a self-returning thenable, so it must not be awaited directly.
const glslang = await new Promise((resolve) => {
  const module = require("@webgpu/glslang/dist/node-devel/glslang.js")();
  module.then(() => {
    delete module.then;
    resolve({ module });
  });
}).then(({ module }) => module);
mkdirSync(out, { recursive: true });
const manifest = {};

for (const [program, [file, vertexName, fragmentName, defined = []]] of Object.entries(PROGRAMS)) {
  const read = templateConstants(file);
  const varyings = {};
  const textures = [];
  const entry = { textures };
  for (const [stage, name] of [["vertex", vertexName], ["fragment", fragmentName]]) {
    const { glsl, uniforms } = rewrite(read(name), stage, varyings, textures, defined);
    let spirv;
    try {
      spirv = glslang.compileGLSL(glsl, stage);
    } catch (error) {
      throw new Error(`${program} ${stage}: ${error}`);
    }
    writeFileSync(join(out, `${program}.${stage}.spv`), Buffer.from(spirv.buffer, spirv.byteOffset, spirv.byteLength));
    entry[stage] = uniforms;
  }
  manifest[program] = entry;
  console.log(`ok ${program}`);
}

writeFileSync(join(out, "manifest.json"), `${JSON.stringify(manifest, null, 1)}\n`);
