import type { Metadata } from "next"
import Link from "next/link"
import { ArrowRightIcon, CalculatorIcon, ListChecksIcon, ShieldCheckIcon, TriangleAlertIcon, UsersIcon } from "lucide-react"

import { Alert, AlertTitle } from "@/components/ui/alert"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardAction, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { InfoTip } from "@/components/shared/info-tip"
import { Stat } from "@/components/shared/stat"
import { StatusBadge } from "@/components/shared/status-badge"
import { ReadinessDonut } from "@/features/charts/readiness-donut"
import { coSuaDoi, duLieu, toi } from "@/lib/data"
import { conNgay, ngay, ty } from "@/lib/format"
import { KET_LUAN } from "@/lib/types"

export const metadata: Metadata = { title: "Tổng quan" }

export default async function TongQuan() {
  const [d, nguoi] = await Promise.all([duLieu(), toi()])
  const xemGia = nguoi?.quyen.includes("xem_gia") ?? false
  const tongYc = d.bang.length
  const dat = d.dem["Đạt"]
  const viec = d.bang.filter((r) => r.kq.ket_luan !== "Đạt").sort((a, b) => a.han.localeCompare(b.han))
  const loiBaoLanh = d.ra_soat.filter((k) => k.ket_luan !== "Đạt")
  const canNhanSu = Object.values(d.goi.nhan_su_can).reduce((a, b) => a + b, 0)
  const nghiGap = d.nghi_van.filter((n) => n.quan_trong)
  const theoPhong = Object.entries(
    viec.reduce<Record<string, number>>((acc, r) => ((acc[r.yc.phong] = (acc[r.yc.phong] ?? 0) + 1), acc), {}),
  )
    .map(([phong, so]) => ({ phong, so }))
    .sort((a, b) => b.so - a.so || a.phong.localeCompare(b.phong, "vi"))
  // Thư chưa nhập ô nào thì chưa có gì để gọi là sai.
  const thu = d.bao_lanh
  const chuaCoThu = !thu.ben_thu_huong && !thu.so_tien && !thu.ngay_hieu_luc && !thu.ngay_het_han
  const sanSang = tongYc > 0 && !viec.length && !loiBaoLanh.length && !d.xep.tong_thieu

  return (
    <>
      {/* Đầu trang: gói đang làm và câu trả lời chính */}
      <section className="flex flex-wrap items-end justify-between gap-6">
        <div className="flex min-w-0 max-w-3xl flex-col items-start gap-2">
          <h1 className="font-heading text-2xl leading-tight font-semibold text-balance">{d.goi.ten}</h1>
          <Badge variant={sanSang ? "success" : "destructive"}>{sanSang ? "Trình ký được" : "Chưa nên trình ký"}</Badge>
        </div>
        <Button asChild>
          <Link href="/ra-soat?tom-tat=1">
            Tóm tắt
            <ArrowRightIcon data-icon="inline-end" />
          </Link>
        </Button>
      </section>

      {!d.sua_doi && coSuaDoi(d) && (
        <Alert className="border-warning/30 bg-warning/5">
          <TriangleAlertIcon className="text-warning!" />
          <AlertTitle>
            Sửa đổi số 1 chưa áp dụng
            {d.van_ban_sua_doi.ngay_dong_thau && (
              <>
                : đóng thầu dời sang <span className="so">{ngay(d.van_ban_sua_doi.ngay_dong_thau)}</span>
              </>
            )}
          </AlertTitle>
        </Alert>
      )}

      <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
        <Stat
          icon={ListChecksIcon}
          tone="success"
          label="Yêu cầu đạt"
          value={
            <>
              {dat}
              <span className="text-base font-medium text-muted-foreground">/{tongYc}</span>
            </>
          }
        />
        <Stat
          icon={ShieldCheckIcon}
          tone={chuaCoThu ? "warning" : loiBaoLanh.length ? "destructive" : "success"}
          label="Bảo lãnh"
          value={chuaCoThu ? "Chưa nhập" : loiBaoLanh.length ? `Xem lại ${loiBaoLanh.length}` : "Khớp"}
        />
        <Stat
          icon={UsersIcon}
          tone={d.xep.tong_thieu || !canNhanSu ? "warning" : "success"}
          label="Nhân sự"
          value={
            <>
              {canNhanSu - d.xep.tong_thieu}
              <span className="text-base font-medium text-muted-foreground">/{canNhanSu}</span>
            </>
          }
        />
        <Stat
          icon={CalculatorIcon}
          tone="primary"
          label="Dự trù"
          value={d.tong ? ty(d.tong) : xemGia ? "Chưa đủ số" : "Không xem được"}
        />
      </div>

      <div className="grid gap-4 xl:grid-cols-[1.6fr_1fr]">
        {/* Việc sắp đến hạn */}
        <Card className="gap-0 pb-0">
          <CardHeader className="border-b">
            <CardTitle>Việc gần hạn</CardTitle>
            <CardAction>
              <Button variant="ghost" size="sm" asChild>
                <Link href="/viec">
                  Tất cả {viec.length}
                  <ArrowRightIcon data-icon="inline-end" />
                </Link>
              </Button>
            </CardAction>
          </CardHeader>
          <CardContent className="px-0">
            <ul className="divide-y">
              {viec.slice(0, 6).map((r) => {
                const con = conNgay(r.han)
                return (
                  <li key={r.yc.ma}>
                    <Link
                      href={`/yeu-cau?ma=${r.yc.ma}`}
                      className="grid grid-cols-[3.25rem_minmax(0,1fr)] items-center gap-x-4 gap-y-2 px-4 py-3 sm:grid-cols-[3.25rem_minmax(0,1fr)_auto] transition-colors hover:bg-muted/50 focus-visible:bg-muted/50 focus-visible:outline-none"
                    >
                      <span className="flex flex-col items-center rounded-lg border bg-background py-1.5 leading-none">
                        <span className="so font-heading text-base font-semibold">{ngay(r.han).slice(0, 2)}</span>
                        <span className="so mt-0.5 text-[10px] text-muted-foreground">th {ngay(r.han).slice(3, 5)}</span>
                      </span>
                      <span className="flex min-w-0 flex-col gap-0.5">
                        <span className="truncate text-sm font-medium">{r.yc.giay_to}</span>
                        <span className="truncate text-xs text-muted-foreground">
                          {r.yc.nguoi || "Chưa giao"}
                          {con <= 7 && <span className="text-destructive"> · {con < 0 ? "quá hạn" : `còn ${con} ngày`}</span>}
                        </span>
                      </span>
                      <span className="col-start-2 sm:col-start-auto">
                        <StatusBadge value={r.kq.ket_luan} />
                      </span>
                    </Link>
                  </li>
                )
              })}
            </ul>
          </CardContent>
        </Card>

        {/* Mức sẵn sàng và việc theo phòng */}
        <Card>
          <CardHeader>
            <CardTitle>Mức sẵn sàng</CardTitle>
          </CardHeader>
          <CardContent className="flex flex-col gap-6">
            <div className="grid grid-cols-1 items-center gap-5 min-[420px]:grid-cols-[auto_1fr]">
              <ReadinessDonut dem={d.dem} />
              <ul className="flex flex-col divide-y">
                {KET_LUAN.map((k) => (
                  <li key={k}>
                    <Link
                      href={`/yeu-cau?kl=${encodeURIComponent(k)}`}
                      className="-mx-2 flex items-center justify-between gap-2 rounded-md px-2 py-2 transition-colors hover:bg-muted/60 focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none"
                    >
                      <StatusBadge value={k} />
                      <span className="so font-heading text-base font-semibold">{d.dem[k]}</span>
                    </Link>
                  </li>
                ))}
              </ul>
            </div>
            {theoPhong.length > 0 && (
              <div className="flex flex-col gap-3 border-t pt-5">
                <span className="text-[13px] font-medium">Theo phòng</span>
                <ul className="flex flex-col gap-2.5">
                  {theoPhong.map((p) => (
                    <li key={p.phong} className="grid grid-cols-[6rem_1fr_1.5rem] items-center gap-3 text-[13px]">
                      <span className="truncate text-muted-foreground">{p.phong}</span>
                      <span className="h-1.5 overflow-hidden rounded-full bg-muted">
                        <span className="block h-full rounded-full bg-primary" style={{ width: `${(100 * p.so) / theoPhong[0].so}%` }} />
                      </span>
                      <span className="so text-right font-medium">{p.so}</span>
                    </li>
                  ))}
                </ul>
              </div>
            )}
          </CardContent>
        </Card>
      </div>

      {nghiGap.length > 0 && (
        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-1">
              Cần làm rõ
              <InfoTip label="Cần làm rõ">Gợi ý để hỏi, rút từ số liệu thị trường, dự trù và báo giá. Không phải kết luận ai sai.</InfoTip>
            </CardTitle>
            <CardAction>
              <Button variant="ghost" size="sm" asChild>
                <Link href="/xac-minh">
                  Tất cả {d.nghi_van.length}
                  <ArrowRightIcon data-icon="inline-end" />
                </Link>
              </Button>
            </CardAction>
          </CardHeader>
          <CardContent>
            <ul className="grid gap-px overflow-hidden rounded-xl border bg-border md:auto-cols-fr md:grid-flow-col">
              {nghiGap.map((n) => (
                <li key={n.ma} className="bg-card p-4 text-sm leading-snug font-medium text-pretty">
                  {n.van_de}
                </li>
              ))}
            </ul>
          </CardContent>
        </Card>
      )}
    </>
  )
}
