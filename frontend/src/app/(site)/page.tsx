import Image from "next/image"
import Link from "next/link"
import { ArrowRightIcon, CircleDashedIcon, LinkIcon, MessageCircleQuestionIcon, ScaleIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { GuaranteeCheck } from "@/features/landing/guarantee-check"
import { ProductTour } from "@/features/landing/product-tour"
import { SiteNav } from "@/features/landing/site-nav"
import { layDuLieuMau } from "@/lib/api"
import { conNgay, ngay } from "@/lib/format"
import { cookies } from "next/headers"
import { LOCALE_COOKIE, localeFrom } from "@/lib/ngon-ngu"

const BUOC = [
  {
    tieu: "Tách hồ sơ mời thầu",
  },
  {
    tieu: "Đối chiếu kho giấy tờ",
  },
  {
    tieu: "Giao việc theo hạn",
  },
  {
    tieu: "Trình giám đốc",
  },
]

const NGUYEN_TAC = [
  {
    icon: CircleDashedIcon,
    tieu: "Thiếu căn cứ thì ghi “Chưa kiểm được”",
  },
  {
    icon: ScaleIcon,
    tieu: "Ngày, tiền, nhân sự tính bằng quy tắc",
  },
  {
    icon: LinkIcon,
    tieu: "Số thị trường luôn kèm nguồn",
  },
  {
    icon: MessageCircleQuestionIcon,
    tieu: "Nêu câu hỏi, không kết luận ai sai",
  },
]


export default async function Landing() {
  // Lấy cả hai trạng thái để phần rà thư bảo lãnh chuyển qua lại mà không tính gì ở trình duyệt.
  const [d, ds] = await Promise.all([layDuLieuMau(false), layDuLieuMau(true)])
  const locale = localeFrom((await cookies()).get(LOCALE_COOKIE)?.value)
  const viec = d.bang.filter((r) => r.kq.ket_luan !== "Đạt").sort((a, b) => a.han.localeCompare(b.han))

  const tour = {
    yeuCau: d.bang.slice(0, 7).map((r) => ({ ma: r.yc.ma, giayTo: r.yc.giay_to, nguoi: r.yc.nguoi, ketLuan: r.kq.ket_luan })),
    nhanSu: d.xep.dong.map((v) => ({ vaiTro: v.vai_tro, can: v.can, co: v.co })),
    lich: [
      ...viec.slice(0, 4).map((r) => ({ ngay: ngay(r.han).slice(0, 5), viec: r.yc.giay_to, con: conNgay(r.han) })),
      { ngay: ngay(d.goi.ngay_dong_thau).slice(0, 5), viec: "Đóng thầu", con: conNgay(d.goi.ngay_dong_thau) },
    ],
    thiTruong: d.ck.goi_tuong_tu.slice(0, 7).map((g) => ({ ten: g.goi, giam: g.giam_gia, trung: g.loai_gia === "trúng" })),
  }

  return (
    <div className="flex min-h-svh flex-col">
      <a
        href="#noi-dung"
        className="sr-only focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:z-50 focus:rounded-md focus:bg-primary focus:px-3 focus:py-2 focus:text-primary-foreground"
      >
        Bỏ qua đến nội dung
      </a>

      <SiteNav locale={locale} />

      <main id="noi-dung" className="flex-1">
        {/* Mở đầu: thư bảo lãnh được rà ngay trên trang */}
        <section className="mx-auto grid max-w-6xl items-center gap-14 overflow-x-clip px-4 pt-14 pb-20 md:px-6 md:pt-20 md:pb-28 lg:grid-cols-[1fr_1.02fr]">
          <div className="flex min-w-0 flex-col items-start gap-7">
            <h1 className="font-heading text-[2.05rem] leading-[1.06] font-semibold tracking-[-0.035em] text-balance min-[380px]:text-[2.5rem] sm:text-6xl">
              Hồ sơ dự thầu,
              <br />
              <span className="text-primary">không sót một chữ.</span>
            </h1>
            <p className="max-w-[34rem] text-lg leading-relaxed text-pretty text-muted-foreground">
              Đối chiếu hồ sơ mời thầu với giấy tờ, nhân sự và bảo lãnh của công ty.
            </p>
            <div className="flex flex-wrap gap-3">
              <Button size="lg" asChild className="h-11 rounded-xl px-5 text-[15px]">
                <Link href="/soi-ho-so">
                  Mở ứng dụng
                  <ArrowRightIcon data-icon="inline-end" />
                </Link>
              </Button>
              <Button size="lg" variant="outline" asChild className="h-11 rounded-xl bg-card/60 px-5 text-[15px]">
                <a href="#cach-lam">Xem cách làm</a>
              </Button>
            </div>
          </div>

          <div className="min-w-0">
          <GuaranteeCheck
            goc={d.ra_soat}
            suaDoi={ds.ra_soat}
            ngayGoc={ngay(d.goi.ngay_dong_thau)}
            ngayMoi={ngay(ds.goi.ngay_dong_thau)}
            soThu={`${d.goi.ma} · ${d.bao_lanh.so_tien != null ? `${d.bao_lanh.so_tien.toLocaleString("vi-VN")} đồng` : "chưa đọc được số tiền"}`}
          />
          </div>
        </section>

        {/* Dải số liệu sau khi đối chiếu */}
        <section aria-label="Một gói thầu sau khi đối chiếu" className="border-y bg-card/50">
          <dl className="mx-auto grid max-w-6xl grid-cols-2 divide-x divide-y px-0 md:grid-cols-4 md:divide-y-0">
            {[
              { so: d.bang.length, nhan: "yêu cầu" },
              { so: d.dem["Thiếu"], nhan: "đang thiếu" },
              { so: d.xep.tong_thieu, nhan: "vị trí trống" },
              { so: d.ck.goi_tuong_tu.length, nhan: "gói tương tự" },
            ].map((x) => (
              <div key={x.nhan} className="flex flex-col-reverse gap-1 px-4 py-6 md:px-8 md:py-8">
                <dt className="text-[13px] leading-snug text-muted-foreground">{x.nhan}</dt>
                <dd className="so font-heading text-3xl font-semibold tracking-tight md:text-4xl">{x.so}</dd>
              </div>
            ))}
          </dl>
        </section>

        {/* Cách làm */}
        <section id="cach-lam" className="scroll-mt-24 py-20 md:py-28">
          <div className="mx-auto max-w-6xl px-4 md:px-6">
            <h2 className="font-heading text-3xl leading-tight font-semibold text-balance md:text-[2.5rem]">
                Cách làm
              </h2>
            <ol className="mt-14 grid gap-px overflow-hidden rounded-2xl border bg-border sm:grid-cols-2 lg:grid-cols-4">
              {BUOC.map((b, i) => (
                <li key={b.tieu} className="flex flex-col gap-3 bg-card p-6 md:p-7">
                  <span className="so font-heading text-sm font-semibold text-primary">Bước {i + 1}</span>
                  <h3 className="font-heading text-lg font-semibold">{b.tieu}</h3>
                </li>
              ))}
            </ol>
          </div>
        </section>

        {/* Màn hình */}
        <section id="man-hinh" className="scroll-mt-24 border-t bg-muted/40 py-20 md:py-28">
          <div className="mx-auto max-w-6xl px-4 md:px-6">
            <div className="mb-12 flex flex-wrap items-end justify-between gap-6">
              <h2 className="font-heading max-w-xl text-3xl leading-tight font-semibold text-balance md:text-[2.5rem]">
                Màn hình
              </h2>
              <Button variant="outline" asChild className="rounded-xl bg-card">
                <Link href="/soi-ho-so">
                  Mở ứng dụng
                  <ArrowRightIcon data-icon="inline-end" />
                </Link>
              </Button>
            </div>
            <ProductTour d={tour} />
          </div>
        </section>

        {/* Nguyên tắc */}
        <section id="nguyen-tac" className="scroll-mt-24 py-20 md:py-28">
          <div className="mx-auto grid max-w-6xl gap-12 px-4 md:px-6 lg:grid-cols-[1fr_1.5fr] lg:gap-20">
            <div className="flex flex-col gap-4 lg:sticky lg:top-28 lg:self-start">
              <h2 className="font-heading text-3xl leading-tight font-semibold text-balance md:text-[2.5rem]">Nguyên tắc</h2>
            </div>
            <ul className="divide-y border-y">
              {NGUYEN_TAC.map((n) => (
                <li key={n.tieu} className="grid grid-cols-[2.5rem_1fr] gap-x-4 py-6">
                  <span className="flex size-10 items-center justify-center rounded-xl bg-primary/8 text-primary ring-1 ring-primary/15">
                    <n.icon className="size-[18px]" />
                  </span>
                  <h3 className="self-center font-heading text-lg font-semibold">{n.tieu}</h3>
                </li>
              ))}
            </ul>
          </div>
        </section>

        {/* Kết */}
        <section className="px-4 pb-20 md:px-6 md:pb-28">
          <div className="relative mx-auto max-w-6xl overflow-hidden rounded-3xl bg-[oklch(0.24_0.09_264)] px-6 py-14 text-white md:px-14 md:py-20">
            <div className="relative flex flex-col gap-8 md:flex-row md:items-end md:justify-between">
              <div className="flex max-w-2xl flex-col gap-3">
                <h2 className="font-heading text-3xl leading-tight font-semibold text-balance md:text-[2.75rem]">
                  Rà gói thầu tiếp theo
                </h2>
              </div>
              <Button size="lg" asChild className="h-12 shrink-0 rounded-xl bg-white px-6 text-[15px] text-[oklch(0.26_0.1_264)] hover:bg-white/90">
                <Link href="/soi-ho-so">
                  Mở ứng dụng
                  <ArrowRightIcon data-icon="inline-end" />
                </Link>
              </Button>
            </div>
          </div>
        </section>
      </main>

      <footer className="border-t">
        <div className="mx-auto flex max-w-6xl flex-col gap-8 px-4 py-12 md:flex-row md:justify-between md:px-6">
          <div className="flex max-w-sm flex-col gap-3">
            <Link href="/" className="flex items-center gap-2.5">
              <Image src="/logo.svg" alt="" width={22} height={22} />
              <span className="font-heading font-semibold">BidProof</span>
            </Link>
            <p className="text-sm text-muted-foreground">Đội AI Match, VNPT AI Hackathon 2026</p>
          </div>
          <nav aria-label="Liên kết cuối trang" className="grid grid-cols-2 gap-x-12 gap-y-2.5 text-sm sm:grid-cols-3">
            {[
              ["/soi-ho-so", "Soi hồ sơ"],
              ["/yeu-cau", "Yêu cầu"],
              ["/ra-soat", "Bảo lãnh"],
              ["/nhan-su", "Nhân sự"],
              ["/viec", "Việc"],
              ["/tim-hieu", "Tìm hiểu"],
            ].map(([h, t]) => (
              <Link key={h} href={h} className="-my-1 py-1 text-muted-foreground transition-colors hover:text-foreground">
                {t}
              </Link>
            ))}
          </nav>
        </div>
      </footer>
    </div>
  )
}
