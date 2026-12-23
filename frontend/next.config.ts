import path from "node:path"
import type { NextConfig } from "next"

const nextConfig: NextConfig = {
  devIndicators: false,
  // Có package-lock.json ở thư mục home; chỉ định gốc để Next không đoán sai.
  outputFileTracingRoot: path.join(__dirname),
  // Ảnh Docker đặt NEXT_OUTPUT=standalone để chỉ chép bản chạy tối thiểu trong .next/standalone.
  // Không bật mặc định: trên Windows bước này cần quyền tạo symlink.
  output: process.env.NEXT_OUTPUT === "standalone" ? "standalone" : undefined,
  poweredByHeader: false,
}

export default nextConfig
