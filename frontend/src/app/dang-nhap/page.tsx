import type { Metadata } from "next"
import Image from "next/image"
import Link from "next/link"

import { ChonTaiKhoanMau, DangNhapForm } from "@/features/phien/dang-nhap-form"
import { layTaiKhoanMau } from "@/lib/api"

export const metadata: Metadata = { title: "Đăng nhập" }
export const dynamic = "force-dynamic"

export default async function DangNhapPage() {
  const mau = await layTaiKhoanMau()
  return (
    <main className="mx-auto flex min-h-dvh w-full max-w-4xl flex-col justify-center gap-8 px-4 py-10">
      <Link href="/" className="flex w-fit items-center gap-2.5">
        <Image src="/logo.svg" alt="" width={28} height={28} />
        <span className="font-heading text-lg font-semibold">BidProof</span>
      </Link>
      <div className={mau.length ? "grid gap-10 md:grid-cols-2" : "max-w-sm"}>
        <section className="flex flex-col gap-5">
          <h1 className="font-heading text-[28px] leading-tight font-semibold">Đăng nhập</h1>
          <DangNhapForm />
          <p className="text-xs text-muted-foreground">Chưa có tài khoản hoặc quên mật khẩu thì hỏi người quản trị của công ty.</p>
        </section>
        {mau.length > 0 && (
          <section className="flex flex-col gap-4">
            <div className="flex flex-col gap-1">
              <h2 className="font-heading text-base font-semibold">Xem theo vai trò</h2>
              <p className="text-sm text-muted-foreground">Không cần mật khẩu. Mỗi vai trò thấy và làm được những việc khác nhau.</p>
            </div>
            <ChonTaiKhoanMau ds={mau} />
          </section>
        )}
      </div>
    </main>
  )
}
