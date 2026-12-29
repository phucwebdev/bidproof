import type { Metadata } from "next"
import { Inter } from "next/font/google"

import { Toaster } from "@/components/ui/sonner"
import { TooltipProvider } from "@/components/ui/tooltip"
import { cookies } from "next/headers"
import { LOCALE_COOKIE, localeFrom } from "@/lib/ngon-ngu"
import { LanguageRuntime } from "@/components/layout/language-runtime"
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

export default async function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  const locale = localeFrom((await cookies()).get(LOCALE_COOKIE)?.value)
  return (
    <html lang={locale} style={{ colorScheme: "light" }} className={inter.variable}>
      <body className="antialiased">
        <>
          <TooltipProvider><LanguageRuntime locale={locale}>{children}</LanguageRuntime></TooltipProvider>
          <Toaster position="bottom-right" />
        </>
      </body>
    </html>
  )
}
