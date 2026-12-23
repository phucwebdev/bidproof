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

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { PageHeader } from "@/components/shared/page-header"
import { SourceLink } from "@/components/shared/source-link"
import { Stat } from "@/components/shared/stat"
import { DanhSachThanh } from "@/features/charts/market-charts"
import { duLieu } from "@/lib/data"
import { pt, so, ty } from "@/lib/format"
import { cn } from "@/lib/utils"

export const metadata: Metadata = { title: "Bên mời thầu" }

const ChuaCo = () => (
  <span className="inline-flex items-center gap-1.5 text-destructive">
    <CircleAlertIcon className="size-3.5" aria-hidden />
    Chưa có thông tin
  </span>
)

export default async function BenMoiThauPage() {
  const d = await duLieu()
  const b = d.nc.ben_moi_thau
  const tongTrung = d.cua_ben.reduce((s, g) => s + g.gia_trung, 0)
  // Chỉ để hiển thị: trung bình đơn giản mức giảm của các gói đã biết.
  const giamTb = d.cua_ben.length ? d.cua_ben.reduce((s, g) => s + g.giam_gia, 0) / d.cua_ben.length : null
  const nam = d.cua_ben.map((g) => g.nam)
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
      k: "Thời gian thanh toán",
      icon: CalendarClockIcon,
      v: b.ngay_thanh_toan ? `${b.ngay_thanh_toan} ngày sau nghiệm thu` : <ChuaCo />,
      thieu: !b.ngay_thanh_toan,
    },
  ]

  return (
    <>
      <PageHeader
        title="Bên mời thầu"
        description={`Điều kiện thanh toán và lịch sử mời thầu của ${b.ten} (${b.loai.toLowerCase()}, ${b.dia_ban}) để cân nhắc trước khi dự thầu.`}
      />

      {d.cua_ben.length > 0 && (
        <div className="grid grid-cols-2 gap-4 sm:grid-cols-3">
          <Stat
            icon={PackageIcon}
            tone="primary"
            label="Gói đã mời"
            value={d.cua_ben.length}
            hint={nam.length ? `Từ năm ${Math.min(...nam)} đến ${Math.max(...nam)}` : undefined}
          />
          <Stat icon={WalletIcon} tone="success" label="Tổng giá trúng" value={ty(tongTrung)} hint="Cộng các gói đã biết" />
          <div className="col-span-2 sm:col-span-1">
            <Stat
              icon={TrendingDownIcon}
              tone="info"
              label="Giảm giá trung bình"
              value={giamTb !== null ? pt(giamTb) : "Chưa rõ"}
              hint="Giá trúng so với giá gói"
            />
          </div>
        </div>
      )}

      <div className="grid items-start gap-6 xl:grid-cols-5">
        <Card className="xl:col-span-3">
          <CardHeader>
            <CardTitle>Điều kiện cần biết</CardTitle>
            <CardDescription>Mục chưa có thông tin nên hỏi bên mời thầu trước khi nộp hồ sơ.</CardDescription>
          </CardHeader>
          <CardContent>
            <dl className="divide-y text-sm">
              {thongTin.map(({ k, icon: Icon, v, thieu }) => (
                <div key={k} className="grid gap-1 py-3 first:pt-0 last:pb-0 sm:grid-cols-[11rem_minmax(0,1fr)] sm:items-center sm:gap-3">
                  <dt className="flex items-center gap-2 text-muted-foreground">
                    <Icon className={cn("size-4", thieu && "text-destructive")} aria-hidden />
                    {k}
                  </dt>
                  <dd className="min-w-0 font-medium">{v}</dd>
                </div>
              ))}
            </dl>
          </CardContent>
        </Card>

        {d.nha_thau_ben.length > 0 && (
          <Card className="xl:col-span-2">
            <CardHeader>
              <CardTitle>Nhà thầu từng trúng</CardTitle>
              <CardDescription>Trúng nhiều gói chưa phải dấu hiệu sai phạm, chỉ là gợi ý để đọc kỹ hồ sơ mời thầu.</CardDescription>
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
              <TableHeader className="bg-muted/50">
                <TableRow>
                  <TableHead className="pl-4">Gói thầu</TableHead>
                  <TableHead className="hidden text-right sm:table-cell">Giá gói</TableHead>
                  <TableHead className="pr-4 text-right md:pr-2">Giá trúng</TableHead>
                  <TableHead className="hidden text-right sm:table-cell">Giảm</TableHead>
                  <TableHead className="hidden text-right lg:table-cell">Đồng/trang</TableHead>
                  <TableHead className="hidden text-right xl:table-cell">Trang/ngày</TableHead>
                  <TableHead className="hidden text-right lg:table-cell">Số nhà thầu</TableHead>
                  <TableHead className="hidden pr-4 md:table-cell">Trúng thầu</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {[...d.cua_ben]
                  .sort((a, b) => b.nam - a.nam)
                  .map((g) => (
                    <TableRow key={g.ten}>
                      <TableCell className="pl-4 whitespace-normal">
                        <div className="font-medium">{g.ten}</div>
                        <div className="flex flex-wrap items-center gap-x-2 text-xs text-muted-foreground">
                          <span>Năm {g.nam}</span>
                          <span className="md:hidden">· {g.trung_thau}</span>
                          <span className="sm:hidden">· Giá gói {ty(g.gia_goi)}</span>
                          {g.nguon.startsWith("http") && (
                            <span>
                              · <SourceLink href={g.nguon} />
                            </span>
                          )}
                        </div>
                      </TableCell>
                      <TableCell className="so hidden text-right sm:table-cell">{ty(g.gia_goi)}</TableCell>
                      <TableCell className="so pr-4 text-right md:pr-2">{ty(g.gia_trung)}</TableCell>
                      <TableCell className="so hidden text-right sm:table-cell">{pt(g.giam_gia)}</TableCell>
                      <TableCell className="so hidden text-right lg:table-cell">{g.don_gia ? so(g.don_gia) : "Chưa rõ"}</TableCell>
                      <TableCell className="so hidden text-right xl:table-cell">
                        {g.trang_moi_ngay ? so(g.trang_moi_ngay) : "Chưa rõ"}
                      </TableCell>
                      <TableCell className="so hidden text-right lg:table-cell">{g.so_nha_thau}</TableCell>
                      <TableCell className="hidden pr-4 md:table-cell">{g.trung_thau}</TableCell>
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
