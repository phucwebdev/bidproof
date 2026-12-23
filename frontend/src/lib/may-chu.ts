import "server-only"

// Địa chỉ backend Rust. Render chỉ đưa tên miền (RENDER_EXTERNAL_HOSTNAME) nên thiếu
// giao thức thì coi là https; trong máy và Docker vẫn đặt đủ dạng http://host:cổng.
const goc = process.env.BIDPROOF_API?.trim() || "http://127.0.0.1:8000"
export const API = (/^https?:\/\//.test(goc) ? goc : `https://${goc}`).replace(/\/+$/, "")
