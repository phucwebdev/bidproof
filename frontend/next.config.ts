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
  // Địa chỉ cũ, giữ để liên kết đã lưu vẫn mở được.
  redirects: async () =>
    [
      ["/tong-quan", "/soi-ho-so"],
      ["/xac-minh", "/soi-ho-so?mau=xam"],
      ["/lich", "/viec?xem=lich"],
      ["/thi-truong", "/tim-hieu/goi-tuong-tu"],
      ["/tim-hieu/thi-truong", "/tim-hieu/goi-tuong-tu"],
      ["/tim-hieu/du-tru", "/tim-hieu/doi-tac?xem=du-tru"],
      ["/tim-hieu/bao-gia", "/tim-hieu/doi-tac?xem=bao-gia"],
      ["/ben-moi-thau", "/tim-hieu/ben-moi-thau"],
      ["/du-tru", "/tim-hieu/doi-tac?xem=du-tru"],
      ["/bao-gia", "/tim-hieu/doi-tac?xem=bao-gia"],
    ].map(([source, destination]) => ({ source, destination, permanent: false })),
}

export default nextConfig
