/**
 * Shared license handshake value, read once instead of being re-declared
 * in every module that needs it.
 *
 * NOTE: any `VITE_*` variable is embedded in the shipped bundle, so this
 * is public by design — obscurity only, not a secret. The real secret
 * should live server-side (see docs/premium-protection-roadmap.md).
 */
export const handshakePassword = import.meta.env.VITE_HANDSHAKE_PASSWORD;
