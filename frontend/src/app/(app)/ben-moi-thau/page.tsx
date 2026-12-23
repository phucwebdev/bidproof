import type { Metadata } from "next"
import {
  BanknoteIcon,
  CalendarClockIcon,
  CircleAlertIcon,
  HandCoinsIcon,
  PackageIcon,
  TrendingDownIcon,
  UserRoundIcon,
  WalletIcon,
  type LucideIcon,
} from "lucide-react"

import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { PageHeader } from "@/components/shared/page-header"
import { InfoTip } from "@/components/shared/info-tip"
import { SourceLink } from "@/components/shared/source-link"
import { Stat, StatGrid } from "@/components/shared/stat"
import { DanhSachThanh } from "@/features/charts/market-charts"
import { duLieu } from "@/lib/data"
import { pt, so, ty } from "@/lib/format"
import { cn } from "@/lib/utils"

export const metadata: Metadata = { title: "Bên mời thầu" }

const ChuaCo = () => (
  <span className="inline-flex items-center gap-1.5 text-destructive">
    <CircleAlertIcon className="size-3.5" aria-hidden />
    Chưa rõ
  </span>
)

export default async function BenMoiThauPage() {
  const d = await duLieu()
  const b = d.nc.ben_moi_thau
  const tongTrung = d.cua_ben.reduce((s, g) => s + g.gia_trung, 0)
  // Chỉ để hiển thị: trung bình đơn giản mức giảm của các gói đã biết.
  const giamTb = d.cua_ben.length ? d.cua_ben.reduce((s, g) => s + g.giam_gia, 0) / d.cua_ben.length : null
  const thongTin: {
    k: string
    icon: LucideIcon
    v: React.ReactNode
    thieu?: boolean
  }[] = [
    { k: "Đầu mối", icon: UserRoundIcon, v: b.nguoi_lien_he },
    { k: "Nguồn vốn", icon: BanknoteIcon, v: b.nguon_von },
    {
      k: "Tạm ứng",
      icon: HandCoinsIcon,
      v: b.tam_ung ?? <ChuaCo />,
      thieu: !b.tam_ung,
    },
    {
      k: "Thanh toán",
      icon: CalendarClockIcon,
      v: b.ngay_thanh_toan ? `${b.ngay_thanh_toan} ngày` : <ChuaCo />,
      thieu: !b.ngay_thanh_toan,
    },
  ]

  return (
    <>
      <PageHeader title="Bên mời thầu"
        info={`${b.ten} (${b.loai.toLowerCase()}, ${b.dia_ban})`}
      />

      {d.cua_ben.length > 0 && (
        <StatGrid cot={3}>
          <Stat
            icon={PackageIcon}
            tone="primary"
            label="Gói đã mời"
            value={d.cua_ben.length}
          />
          <Stat icon={WalletIcon} tone="success" label="Tổng giá trúng" value={ty(tongTrung)} />
            <Stat
              icon={TrendingDownIcon}
              tone="info"
              label="Giảm trung bình"
              value={giamTb !== null ? pt(giamTb) : "Chưa rõ"}
            />
        </StatGrid>
      )}

      <div className="grid items-start gap-6 xl:grid-cols-5">
        <Card className="xl:col-span-3">
          <CardHeader>
            <CardTitle>Điều kiện</CardTitle>
          </CardHeader>
          <CardContent className="px-0">
            <dl className="-my-(--card-spacing) divide-y text-[13px]">
              {thongTin.map(({ k, icon: Icon, v, thieu }) => (
                <div key={k} className="grid grid-cols-[8.5rem_minmax(0,1fr)] sm:grid-cols-[11rem_minmax(0,1fr)]">
                  <dt className="flex items-center gap-2 border-r bg-muted/50 px-3 py-2.5">
                    <Icon className={cn("size-4", thieu && "text-destructive")} aria-hidden />
                    {k}
                  </dt>
                  <dd className="min-w-0 px-3 py-2.5 font-medium">{v}</dd>
                </div>
              ))}
            </dl>
          </CardContent>
        </Card>

        {d.nha_thau_ben.length > 0 && (
          <Card className="xl:col-span-2">
            <CardHeader>
              <CardTitle className="flex items-center gap-1">
              Nhà thầu từng trúng
              <InfoTip label="Nhà thầu từng trúng">Trúng nhiều gói chưa phải dấu hiệu sai phạm.</InfoTip>
            </CardTitle>
            </CardHeader>
            <CardContent>
              <DanhSachThanh
                xepDoc
                label="Nhà thầu từng trúng"
                items={d.nha_thau_ben.map((n) => ({
                  key: n.ten,
                  label: n.ten,
                  value: n.tien,
                  display: `${ty(n.tien)} · ${n.so_goi} gói`,
                  noiBat: true,
                }))}
              />
            </CardContent>
          </Card>
        )}
      </div>

      {d.cua_ben.length > 0 && (
        <section className="flex flex-col gap-3">
          <h2 className="text-base font-semibold">Các gói trước đây</h2>
          <Card className="py-0">
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>Gói thầu</TableHead>
                  <TableHead className="hidden text-right sm:table-cell">Năm</TableHead>
                  <TableHead className="hidden text-right sm:table-cell">Giá gói</TableHead>
                  <TableHead className="text-right">Giá trúng</TableHead>
                  <TableHead className="hidden text-right sm:table-cell">Giảm</TableHead>
                  <TableHead className="hidden text-right lg:table-cell">Đồng/trang</TableHead>
                  <TableHead className="hidden text-right xl:table-cell">Trang/ngày</TableHead>
                  <TableHead className="hidden text-right lg:table-cell">Số nhà thầu</TableHead>
                  <TableHead className="hidden md:table-cell">Trúng thầu</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {[...d.cua_ben]
                  .sort((a, b) => b.nam - a.nam)
                  .map((g) => (
                    <TableRow key={g.ten}>
                      <TableCell className="whitespace-normal">
                        <div className="flex items-center gap-1 font-medium">
                          {g.ten}
                          {g.nguon.startsWith("http") && <SourceLink href={g.nguon} />}
                        </div>
                        <div className="flex flex-wrap items-center gap-x-2 text-xs text-muted-foreground md:hidden">
                          <span className="sm:hidden">{g.nam}</span>
                          <span className="md:hidden">· {g.trung_thau}</span>
                          <span className="sm:hidden">· {ty(g.gia_goi)}</span>
                        </div>
                      </TableCell>
                      <TableCell className="so hidden text-right sm:table-cell">{g.nam}</TableCell>
                      <TableCell className="so hidden text-right sm:table-cell">{ty(g.gia_goi)}</TableCell>
                      <TableCell className="so text-right">{ty(g.gia_trung)}</TableCell>
                      <TableCell className="so hidden text-right sm:table-cell">{pt(g.giam_gia)}</TableCell>
                      <TableCell className="so hidden text-right lg:table-cell">{g.don_gia ? so(g.don_gia) : "Chưa rõ"}</TableCell>
                      <TableCell className="so hidden text-right xl:table-cell">
                        {g.trang_moi_ngay ? so(g.trang_moi_ngay) : "Chưa rõ"}
                      </TableCell>
                      <TableCell className="so hidden text-right lg:table-cell">{g.so_nha_thau}</TableCell>
                      <TableCell className="hidden md:table-cell">{g.trung_thau}</TableCell>
                    </TableRow>
                  ))}
              </TableBody>
            </Table>
          </Card>
        </section>
      )}
    </>
  )
}
