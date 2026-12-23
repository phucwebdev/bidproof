import type { Metadata } from "next"
import Image from "next/image"
import Link from "next/link"

import { DangNhapForm } from "@/features/phien/dang-nhap-form"

export const metadata: Metadata = { title: "Đăng nhập" }

export default function DangNhapPage() {
  return (
    <main className="mx-auto flex min-h-dvh w-full max-w-sm flex-col justify-center gap-8 px-4 py-10">
      <Link href="/" className="flex w-fit items-center gap-2.5">
        <Image src="/logo.svg" alt="" width={28} height={28} />
        <span className="font-heading text-lg font-semibold">BidProof</span>
      </Link>
      <section className="flex flex-col gap-5">
        <h1 className="font-heading text-[28px] leading-tight font-semibold">Đăng nhập</h1>
        <DangNhapForm />
        <p className="text-xs text-muted-foreground">Quên mật khẩu? Hỏi quản trị.</p>
      </section>
    </main>
  )
}
