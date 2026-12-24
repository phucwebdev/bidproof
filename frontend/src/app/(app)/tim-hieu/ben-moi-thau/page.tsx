import type { Metadata } from "next"
import {
  BanIcon,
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
import { GiamGia } from "@/components/shared/goi-cong-khai"
import { InfoTip } from "@/components/shared/info-tip"
import { SourceLink } from "@/components/shared/source-link"
import { Stat, StatGrid } from "@/components/shared/stat"
import { LienHeBen } from "@/features/ben-moi-thau/lien-he"
import { DanhSachThanh } from "@/features/charts/market-charts"
import { TimHieuHeader } from "@/features/tim-hieu/header"
import { layThamMuu } from "@/lib/api"
import { duLieu } from "@/lib/data"
import { ngay, pt, ty } from "@/lib/format"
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
  const t = await layThamMuu(d.goi.ma, d.sua_doi)
  const thongTin: {
    k: string
    icon: LucideIcon
    v: React.ReactNode
    thieu?: boolean
  }[] = [
    { k: "Đầu mối", icon: UserRoundIcon, v: b.nguoi_lien_he || <ChuaCo />, thieu: !b.nguoi_lien_he },
    { k: "Nguồn vốn", icon: BanknoteIcon, v: b.nguon_von || <ChuaCo />, thieu: !b.nguon_von },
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
      <TimHieuHeader
        dang="/tim-hieu/ben-moi-thau"
        info={`${[t.ben.ten, b.loai.toLowerCase(), t.ben.tinh].filter(Boolean).join(", ")}.${t.den_ngay ? ` Dữ liệu đến ${ngay(t.den_ngay)}.` : ""}`}
      />

      {t.ben.so_goi > 0 && (
        <StatGrid cot={4}>
          <Stat icon={PackageIcon} label="Gói đã mời" value={t.ben.so_goi} info="Mọi lĩnh vực có trong dữ liệu." />
          <Stat icon={WalletIcon} tone="success" label="Tổng giá trúng" value={ty(t.ben.tong_trung)} />
          <Stat icon={TrendingDownIcon} tone="info" label="Giảm mức giữa" value={t.ben.giam_giua !== null ? pt(t.ben.giam_giua) : "Chưa rõ"} />
          <Stat icon={BanIcon} tone="warning" label="Đã hủy" value={t.ben.so_huy} />
        </StatGrid>
      )}

      {t.ben.van_de.length > 0 && (
        <Card className="gap-0 pb-0">
          <CardHeader>
            <CardTitle className="flex items-center gap-1">
              Cần hỏi
              <InfoTip label="Cần hỏi">Điểm rút từ các gói trước, để chuẩn bị câu hỏi. Chưa phải kết luận về bên mời thầu.</InfoTip>
            </CardTitle>
          </CardHeader>
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Điểm</TableHead>
                <TableHead className="hidden md:table-cell">Câu hỏi</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {t.ben.van_de.map((v) => (
                <TableRow key={v.ma}>
                  <TableCell className="align-top whitespace-normal">
                    <div className="font-medium">{v.van_de}</div>
                    <div className="text-xs text-pretty text-muted-foreground">{v.can_cu}</div>
                    <div className="mt-1.5 md:hidden">{v.cau_hoi}</div>
                  </TableCell>
                  <TableCell className="hidden align-top whitespace-normal md:table-cell">{v.cau_hoi}</TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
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

        {t.ben.nha_thau.length > 0 && (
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
                items={t.ben.nha_thau.slice(0, 8).map((n) => ({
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

      <div className={cn("grid items-start gap-6", t.sua && t.tin.length > 0 && "xl:grid-cols-2")}>
        {t.sua && <LienHeBen ds={t.lien_he} maGoi={d.goi.ma} />}
        {t.tin.length > 0 && (
          <Card className="gap-0 pb-0">
            <CardHeader>
              <CardTitle>Tin nhắc đến</CardTitle>
            </CardHeader>
            <ul className="divide-y border-t">
              {t.tin.map((x) => (
                <li key={x.link} className="flex items-start gap-3 px-4 py-3 text-[13px]">
                  <span className="min-w-0 flex-1 text-pretty">{x.tieu_de}</span>
                  <SourceLink href={x.link} />
                </li>
              ))}
            </ul>
          </Card>
        )}
      </div>

      {t.ben.goi.length > 0 && (
        <section className="flex flex-col gap-3">
          <h2 className="text-base font-semibold">Các gói trước đây</h2>
          <Card className="py-0">
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>Gói thầu</TableHead>
                  <TableHead className="hidden sm:table-cell">Ngày đăng</TableHead>
                  <TableHead className="hidden lg:table-cell">Hình thức</TableHead>
                  <TableHead className="text-right">Giá gói</TableHead>
                  <TableHead className="hidden text-right sm:table-cell">Kết quả</TableHead>
                  <TableHead className="hidden text-right lg:table-cell">Số nhà thầu</TableHead>
                  <TableHead className="hidden md:table-cell">Bên trúng</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {t.ben.goi.map((g) => (
                  <TableRow key={g.ma}>
                    <TableCell className="whitespace-normal">
                      <div className="flex items-center gap-1">
                        {g.ten}
                        {g.nguon.startsWith("http") && <SourceLink href={g.nguon} />}
                      </div>
                      <div className="mt-0.5 flex flex-wrap items-center gap-x-2 text-xs text-muted-foreground md:hidden">
                        <span className="so sm:hidden">{ngay(g.ngay_dang)}</span>
                        <span>{g.nha_thau.join(", ")}</span>
                        <span className="sm:hidden">
                          <GiamGia goi={g} />
                        </span>
                      </div>
                    </TableCell>
                    <TableCell className="so hidden sm:table-cell">{ngay(g.ngay_dang)}</TableCell>
                    <TableCell className="hidden lg:table-cell">{g.hinh_thuc || "Chưa rõ"}</TableCell>
                    <TableCell className="so text-right">{ty(g.gia_goi)}</TableCell>
                    <TableCell className="hidden text-right sm:table-cell">
                      <GiamGia goi={g} />
                    </TableCell>
                    <TableCell className="so hidden text-right lg:table-cell">{g.so_nha_thau ?? "Chưa rõ"}</TableCell>
                    <TableCell className="hidden whitespace-normal md:table-cell">{g.nha_thau.join(", ")}</TableCell>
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
