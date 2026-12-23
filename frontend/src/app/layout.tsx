import type { Metadata } from "next"
import { Be_Vietnam_Pro, Familjen_Grotesk } from "next/font/google"

import { Toaster } from "@/components/ui/sonner"
import { TooltipProvider } from "@/components/ui/tooltip"
import "./globals.css"

const body = Be_Vietnam_Pro({
  variable: "--font-body",
  subsets: ["latin", "vietnamese"],
  weight: ["400", "500", "600", "700"],
})

const display = Familjen_Grotesk({
  variable: "--font-display",
  subsets: ["latin", "vietnamese"],
  weight: ["500", "600", "700"],
})

export const metadata: Metadata = {
  title: { default: "BidProof", template: "%s · BidProof" },
  description: "Rà hồ sơ dự thầu gói số hóa tài liệu: thiếu gì, xin ai, sai chỗ nào trước khi nộp.",
}

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="vi" style={{ colorScheme: "light" }} className={`${body.variable} ${display.variable}`}>
      <body className="antialiased">
        <>
          <TooltipProvider>{children}</TooltipProvider>
          <Toaster position="bottom-right" />
        </>
      </body>
    </html>
  )
}
