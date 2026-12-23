import type { Metadata } from "next"
import { Inter } from "next/font/google"

import { Toaster } from "@/components/ui/sonner"
import { TooltipProvider } from "@/components/ui/tooltip"
import "./globals.css"

// Một phông cho cả giao diện. Trục opsz tự đổi nét chữ cho tiêu đề và số lớn.
const inter = Inter({
  variable: "--font-inter",
  subsets: ["latin", "vietnamese"],
  axes: ["opsz"],
})

export const metadata: Metadata = {
  title: { default: "BidProof", template: "%s · BidProof" },
  description: "Rà hồ sơ dự thầu gói số hóa tài liệu: thiếu gì, xin ai, sai chỗ nào trước khi nộp.",
}

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="vi" style={{ colorScheme: "light" }} className={inter.variable}>
      <body className="antialiased">
        <>
          <TooltipProvider>{children}</TooltipProvider>
          <Toaster position="bottom-right" />
        </>
      </body>
    </html>
  )
}
