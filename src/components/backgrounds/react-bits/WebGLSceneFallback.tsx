import type { CSSProperties } from "react";

type WebGLSceneFallbackProps = {
  scene: "darkVeil" | "dither" | "dotGrid" | "faultyTerminal" | "ferrofluid" | "floatingLines" | "galaxy" | "ballpit" | "acidSquares" | "antigravity" | "balatro" | "crtWarp" | "iridescence" | "lineWaves" | "heatwave" | "lineSpiral" | "silk" | "beamOfLife" | "plainGradientAnimation" | "freesprit" | "cosmicSingularity";
  isDark: boolean;
};

const sceneStyles: Record<WebGLSceneFallbackProps["scene"], (isDark: boolean) => CSSProperties> = {
  darkVeil: (isDark) => ({
    background: isDark
      ? "radial-gradient(ellipse at 28% 34%, rgba(119, 64, 255, .64), transparent 48%), radial-gradient(ellipse at 74% 68%, rgba(38, 164, 255, .34), transparent 45%), linear-gradient(135deg, #080918, #11102a 54%, #080918)"
      : "radial-gradient(ellipse at 28% 34%, rgba(78, 105, 239, .38), transparent 48%), radial-gradient(ellipse at 74% 68%, rgba(49, 180, 220, .24), transparent 45%), linear-gradient(135deg, #eef2ff, #ffffff 54%, #e9edff)",
  }),
  dither: (isDark) => ({
    backgroundColor: isDark ? "#080a1b" : "#f5f6ff",
    backgroundImage: isDark
      ? "radial-gradient(circle, rgba(78, 203, 255, .72) 1px, transparent 1.5px), linear-gradient(135deg, #080a1b, #17113b 55%, #08182a)"
      : "radial-gradient(circle, rgba(78, 98, 205, .62) 1px, transparent 1.5px), linear-gradient(135deg, #eef2ff, #ffffff 55%, #e7f2ff)",
    backgroundSize: "7px 7px, cover",
    backgroundPosition: "center, center",
  }),
  dotGrid: (isDark) => ({
    backgroundColor: isDark ? "#080a1b" : "#f5f6ff",
    backgroundImage: `radial-gradient(circle, ${isDark ? "rgba(119, 101, 157, .82)" : "rgba(83, 63, 157, .48)"} 2px, transparent 2.5px)`,
    backgroundSize: "24px 24px",
    backgroundPosition: "center",
  }),
  faultyTerminal: (isDark) => ({
    backgroundColor: isDark ? "#06100a" : "#eff8f2",
    backgroundImage: isDark
      ? "repeating-linear-gradient(0deg, transparent 0 5px, rgba(98, 255, 155, .08) 6px), radial-gradient(ellipse at 50% 45%, rgba(32, 191, 105, .28), transparent 60%)"
      : "repeating-linear-gradient(0deg, transparent 0 5px, rgba(8, 119, 74, .07) 6px), radial-gradient(ellipse at 50% 45%, rgba(49, 176, 115, .2), transparent 60%)",
  }),
  ferrofluid: (isDark) => ({
    background: isDark
      ? "radial-gradient(ellipse at 42% 64%, rgba(255, 65, 172, .78), transparent 25%), radial-gradient(ellipse at 63% 48%, rgba(47, 198, 255, .66), transparent 32%), radial-gradient(ellipse at 35% 40%, rgba(128, 73, 255, .6), transparent 40%), #080a16"
      : "radial-gradient(ellipse at 42% 64%, rgba(198, 37, 131, .45), transparent 25%), radial-gradient(ellipse at 63% 48%, rgba(39, 123, 187, .34), transparent 32%), radial-gradient(ellipse at 35% 40%, rgba(112, 69, 197, .3), transparent 40%), #f6f6ff",
  }),
  floatingLines: (isDark) => ({
    background: isDark
      ? "radial-gradient(ellipse at 50% 110%, rgba(54, 223, 255, .38), transparent 56%), radial-gradient(ellipse at 46% 94%, transparent 40%, rgba(118, 85, 255, .38) 41%, transparent 42%), radial-gradient(ellipse at 55% 105%, transparent 48%, rgba(255, 61, 183, .34) 49%, transparent 50%), #080a1b"
      : "radial-gradient(ellipse at 50% 110%, rgba(22, 141, 183, .24), transparent 56%), radial-gradient(ellipse at 46% 94%, transparent 40%, rgba(98, 73, 214, .27) 41%, transparent 42%), radial-gradient(ellipse at 55% 105%, transparent 48%, rgba(197, 35, 145, .23) 49%, transparent 50%), #f6f7ff",
  }),
  galaxy: (isDark) => ({
    backgroundColor: isDark ? "#050818" : "#f0f3ff",
    backgroundImage: isDark
      ? "radial-gradient(1px 1px at 13% 22%, #c696ff 99%, transparent), radial-gradient(1px 1px at 78% 16%, #82efff 99%, transparent), radial-gradient(1.5px 1.5px at 55% 67%, #fff0a0 99%, transparent), radial-gradient(1px 1px at 34% 82%, #82efff 99%, transparent), radial-gradient(ellipse at 50% 48%, rgba(80, 59, 150, .35), transparent 62%)"
      : "radial-gradient(1px 1px at 13% 22%, #7140c5 99%, transparent), radial-gradient(1px 1px at 78% 16%, #2268b8 99%, transparent), radial-gradient(1.5px 1.5px at 55% 67%, #cd7a38 99%, transparent), radial-gradient(1px 1px at 34% 82%, #2268b8 99%, transparent), radial-gradient(ellipse at 50% 48%, rgba(139, 127, 207, .2), transparent 62%)",
  }),
  ballpit: (isDark) => ({
    backgroundColor: isDark ? "#080a1b" : "#f5f6ff",
    backgroundImage: isDark
      ? "radial-gradient(circle at 22% 38%, #ff3d9a 0 5%, transparent 5.5%), radial-gradient(circle at 48% 62%, #39dfff 0 7%, transparent 7.5%), radial-gradient(circle at 72% 35%, #ffd24a 0 6%, transparent 6.5%), radial-gradient(circle at 81% 73%, #8d72ff 0 8%, transparent 8.5%), radial-gradient(circle at 32% 80%, #8d72ff 0 4%, transparent 4.5%)"
      : "radial-gradient(circle at 22% 38%, #c9287b 0 5%, transparent 5.5%), radial-gradient(circle at 48% 62%, #188bbd 0 7%, transparent 7.5%), radial-gradient(circle at 72% 35%, #e59b25 0 6%, transparent 6.5%), radial-gradient(circle at 81% 73%, #654bcc 0 8%, transparent 8.5%), radial-gradient(circle at 32% 80%, #654bcc 0 4%, transparent 4.5%)",
  }),
  acidSquares: (isDark) => ({
    backgroundColor: isDark ? "#080a1b" : "#f5f6ff",
    backgroundImage: isDark
      ? "repeating-linear-gradient(45deg, transparent 0 22px, rgba(255, 79, 184, .6) 23px 24px, transparent 25px 46px), repeating-linear-gradient(-45deg, transparent 0 22px, rgba(59, 107, 255, .55) 23px 24px, transparent 25px 46px), radial-gradient(ellipse at center, #26153d, #080a1b 78%)"
      : "repeating-linear-gradient(45deg, transparent 0 22px, rgba(212, 45, 155, .42) 23px 24px, transparent 25px 46px), repeating-linear-gradient(-45deg, transparent 0 22px, rgba(51, 89, 200, .38) 23px 24px, transparent 25px 46px), radial-gradient(ellipse at center, #ffffff, #eef0ff 78%)",
  }),
  antigravity: (isDark) => ({
    backgroundColor: isDark ? "#080a1b" : "#f5f6ff",
    backgroundImage: isDark
      ? "radial-gradient(ellipse at 50% 50%, rgba(255, 92, 82, .45), transparent 38%), radial-gradient(ellipse at 53% 49%, rgba(255, 173, 66, .34), transparent 50%), radial-gradient(ellipse at 50% 50%, rgba(255, 111, 174, .24), transparent 65%)"
      : "radial-gradient(ellipse at 50% 50%, rgba(201, 60, 54, .28), transparent 38%), radial-gradient(ellipse at 53% 49%, rgba(226, 123, 36, .22), transparent 50%), radial-gradient(ellipse at 50% 50%, rgba(193, 74, 110, .18), transparent 65%)",
  }),
  balatro: (isDark) => ({
    backgroundColor: isDark ? "#100d24" : "#f3f4ff",
    backgroundImage: isDark
      ? "conic-gradient(from 30deg at 50% 50%, #ff3c8c, #130e2a, #17c9ff, #251043, #ff3c8c)"
      : "conic-gradient(from 30deg at 50% 50%, #d72670, #f3f4ff, #326ad8, #e7dfff, #d72670)",
  }),
  crtWarp: (isDark) => ({
    backgroundColor: isDark ? "#06120f" : "#eef4ff",
    backgroundImage: isDark
      ? "repeating-linear-gradient(0deg, transparent 0 3px, rgba(127, 255, 210, .11) 4px), radial-gradient(ellipse at 50% 50%, rgba(28, 133, 99, .4), transparent 70%)"
      : "repeating-linear-gradient(0deg, transparent 0 3px, rgba(36, 95, 199, .08) 4px), radial-gradient(ellipse at 50% 50%, rgba(77, 129, 220, .3), transparent 70%)",
  }),
  lineWaves: (isDark) => ({
    backgroundColor: isDark ? "#0a0f1e" : "#eef1f6",
    backgroundImage: isDark
      ? "repeating-linear-gradient(123deg, transparent 0 13px, rgba(255,255,255,.34) 14px 15px, transparent 16px 29px), radial-gradient(ellipse at 50% 55%, rgba(129,140,248,.35), transparent 60%), linear-gradient(135deg, #0a0f1e, #131a2e 55%, #0a0f1e)"
      : "repeating-linear-gradient(123deg, transparent 0 13px, rgba(71,85,105,.38) 14px 15px, transparent 16px 29px), radial-gradient(ellipse at 50% 55%, rgba(99,102,241,.22), transparent 60%), linear-gradient(135deg, #eef1f6, #ffffff 55%, #e6ebf5)",
  }),
  heatwave: (isDark) => ({
    backgroundColor: isDark ? "#0d0a26" : "#eef0ff",
    backgroundImage: isDark
      ? "repeating-radial-gradient(circle at 50% 108%, rgba(122,110,230,.5) 0 9px, rgba(142,178,234,.42) 9px 20px, rgba(110,140,60,.38) 20px 31px, rgba(214,242,239,.34) 31px 42px, rgba(242,212,140,.4) 42px 53px, transparent 53px 66px), radial-gradient(ellipse at 50% 100%, rgba(122,110,230,.45), transparent 60%), linear-gradient(180deg, #0d0a26, #171038 60%, #0d0a26)"
      : "repeating-radial-gradient(circle at 50% 108%, rgba(67,56,202,.4) 0 9px, rgba(37,99,235,.36) 9px 20px, rgba(77,124,15,.32) 20px 31px, rgba(13,148,136,.3) 31px 42px, rgba(217,119,6,.34) 42px 53px, transparent 53px 66px), radial-gradient(ellipse at 50% 100%, rgba(67,56,202,.3), transparent 60%), linear-gradient(180deg, #eef0ff, #ffffff 55%, #e3e8ff)",
  }),
  lineSpiral: (isDark) => ({
    backgroundColor: isDark ? "#050816" : "#eef1f8",
    backgroundImage: isDark
      ? "repeating-conic-gradient(from 0deg at 50% 50%, rgba(127,178,255,.3) 0deg 1.2deg, transparent 1.2deg 16deg), radial-gradient(circle at 50% 50%, rgba(242,245,255,.55) 0, rgba(127,178,255,.3) 6%, rgba(47,107,255,.22) 22%, transparent 62%), radial-gradient(circle at 50% 50%, transparent 55%, rgba(0,0,0,.55) 100%)"
      : "repeating-conic-gradient(from 0deg at 50% 50%, rgba(37,99,235,.34) 0deg 1.2deg, transparent 1.2deg 16deg), radial-gradient(circle at 50% 50%, rgba(71,85,105,.4) 0, rgba(37,99,235,.28) 8%, rgba(47,107,255,.18) 24%, transparent 62%), radial-gradient(circle at 50% 50%, transparent 55%, rgba(148,163,184,.3) 100%)",
  }),
  silk: (isDark) => ({
    backgroundColor: isDark ? "#141118" : "#f4f2f8",
    backgroundImage: isDark
      ? "repeating-linear-gradient(115deg, rgba(139,132,150,.3) 0 26px, rgba(90,84,104,.28) 26px 58px, rgba(255,255,255,.16) 58px 66px, rgba(60,54,74,.3) 66px 96px), radial-gradient(ellipse at 30% 18%, rgba(255,255,255,.14), transparent 55%), linear-gradient(160deg, #1b1722, #141118 60%, #100d14)"
      : "repeating-linear-gradient(115deg, rgba(164,157,184,.4) 0 26px, rgba(205,200,220,.35) 26px 58px, rgba(255,255,255,.75) 58px 66px, rgba(180,173,200,.3) 66px 96px), radial-gradient(ellipse at 30% 18%, rgba(255,255,255,.8), transparent 55%), linear-gradient(160deg, #ffffff, #f4f2f8 60%, #ece9f3)",
  }),
  plainGradientAnimation: (isDark) => ({
    backgroundColor: isDark ? "#120f17" : "#fdf9f4",
    backgroundImage: isDark
      ? "radial-gradient(ellipse at 72% 62%, rgba(254,215,170,.5), transparent 55%), radial-gradient(ellipse at 30% 35%, rgba(249,115,22,.45), transparent 60%), linear-gradient(55deg, #120f17, #2a0f0a 34%, #9a3412 58%, #f97316 82%, #fed7aa)"
      : "radial-gradient(ellipse at 72% 62%, rgba(249,115,22,.35), transparent 55%), radial-gradient(ellipse at 30% 35%, rgba(154,52,18,.28), transparent 60%), linear-gradient(55deg, #ffffff, #fed7aa 38%, #f97316 68%, #c2410c 88%, #7c2d12)",
  }),
  freesprit: (isDark) => ({
    backgroundColor: isDark ? "#120f17" : "#f5f6ff",
    backgroundImage: isDark
      ? "repeating-linear-gradient(93deg, transparent 0 24px, rgba(255,255,255,.4) 25px 26px, transparent 27px 52px), radial-gradient(ellipse at 50% 40%, rgba(255,255,255,.12), transparent 60%), linear-gradient(180deg, #120f17, #171221)"
      : "repeating-linear-gradient(93deg, transparent 0 24px, rgba(30,41,59,.35) 25px 26px, transparent 27px 52px), radial-gradient(ellipse at 50% 40%, rgba(99,102,241,.14), transparent 60%), linear-gradient(180deg, #f5f6ff, #ffffff)",
  }),
  cosmicSingularity: (isDark) => ({
    backgroundColor: isDark ? "#050505" : "#f4f4f5",
    backgroundImage: isDark
      ? "radial-gradient(circle at 50% 50%, #000000 0 7%, rgba(255,255,255,.95) 8%, rgba(255,255,255,.35) 9.5%, transparent 13%), radial-gradient(circle at 50% 50%, transparent 13%, rgba(255,255,255,.28) 16%, transparent 24%), radial-gradient(1px 1px at 18% 22%, rgba(255,255,255,.8) 99%, transparent), radial-gradient(1px 1px at 76% 30%, rgba(255,255,255,.7) 99%, transparent), radial-gradient(1.5px 1.5px at 62% 74%, rgba(255,255,255,.8) 99%, transparent), radial-gradient(1px 1px at 30% 80%, rgba(255,255,255,.6) 99%, transparent), linear-gradient(#050505, #050505)"
      : "radial-gradient(circle at 50% 50%, #f4f4f5 0 7%, rgba(10,10,10,.85) 8%, rgba(10,10,10,.3) 9.5%, transparent 13%), radial-gradient(circle at 50% 50%, transparent 13%, rgba(10,10,10,.25) 16%, transparent 24%), radial-gradient(1px 1px at 18% 22%, rgba(10,10,10,.45) 99%, transparent), radial-gradient(1px 1px at 76% 30%, rgba(10,10,10,.4) 99%, transparent), radial-gradient(1.5px 1.5px at 62% 74%, rgba(10,10,10,.45) 99%, transparent), radial-gradient(1px 1px at 30% 80%, rgba(10,10,10,.35) 99%, transparent), linear-gradient(#f4f4f5, #f4f4f5)",
  }),
  beamOfLife: (isDark) => ({
    backgroundColor: isDark ? "#0b1120" : "#94a3b8",
    backgroundImage: isDark
      ? "repeating-linear-gradient(97deg, transparent 0 34px, rgba(255,255,255,.28) 35px 36px, transparent 37px 78px), radial-gradient(ellipse at 50% 0%, rgba(148,163,184,.5), transparent 55%), linear-gradient(180deg, #1e293b, #0b1120 70%)"
      : "repeating-linear-gradient(97deg, transparent 0 34px, rgba(71,85,105,.3) 35px 36px, transparent 37px 78px), radial-gradient(ellipse at 50% 0%, rgba(255,255,255,.55), transparent 55%), linear-gradient(180deg, #cbd5e1, #94a3b8 75%)",
  }),
  iridescence: (isDark) => ({
    backgroundColor: isDark ? "#0d1027" : "#f4f5ff",
    backgroundImage: isDark
      ? "radial-gradient(ellipse at 27% 55%, rgba(102, 90, 255, .58), transparent 45%), radial-gradient(ellipse at 72% 45%, rgba(255, 107, 193, .44), transparent 48%), radial-gradient(ellipse at 50% 84%, rgba(50, 213, 232, .28), transparent 44%)"
      : "radial-gradient(ellipse at 27% 55%, rgba(94, 139, 255, .36), transparent 45%), radial-gradient(ellipse at 72% 45%, rgba(232, 130, 172, .31), transparent 48%), radial-gradient(ellipse at 50% 84%, rgba(103, 193, 200, .24), transparent 44%)",
  }),
};

/** Visible only when the platform cannot initialize the scene's WebGL renderer. */
export function WebGLSceneFallback({ scene, isDark }: WebGLSceneFallbackProps) {
  return (
    <div
      aria-hidden="true"
      className="pointer-events-none fixed inset-0 z-[1]"
      style={sceneStyles[scene](isDark)}
    />
  );
}
