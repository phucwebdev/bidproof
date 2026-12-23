import path from "node:path"
import type { NextConfig } from "next"

const nextConfig: NextConfig = {
  devIndicators: false,
  // Có package-lock.json ở thư mục home; chỉ định gốc để Next không đoán sai.
  outputFileTracingRoot: path.join(__dirname),
}

export default nextConfig
