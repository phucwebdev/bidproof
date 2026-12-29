import type { Metadata } from "next"
import Image from "next/image"
import Link from "next/link"

import { DangNhapForm } from "@/features/phien/dang-nhap-form"
import { cookies } from "next/headers"
import { LanguageToggle } from "@/components/layout/language-toggle"
import { LOCALE_COOKIE, localeFrom, t } from "@/lib/ngon-ngu"

export const metadata: Metadata = { title: "Đăng nhập" }

export default async function DangNhapPage() {
  const locale = localeFrom((await cookies()).get(LOCALE_COOKIE)?.value)
  return (
    <main className="mx-auto flex min-h-dvh w-full max-w-sm flex-col justify-center gap-8 px-4 py-10">
      <Link href="/" className="flex w-fit items-center gap-2.5">
        <Image src="/logo.svg" alt="" width={28} height={28} />
        <span className="font-heading text-lg font-semibold">BidProof</span>
      </Link>
      <section className="flex flex-col gap-5">
        <div className="flex items-center justify-between"><h1 className="font-heading text-[28px] leading-tight font-semibold">{t(locale, "login")}</h1><LanguageToggle locale={locale} /></div>
        <DangNhapForm locale={locale} />
        <p className="text-xs text-muted-foreground">{t(locale, "forgotPassword")}</p>
      </section>
    </main>
  )
}
