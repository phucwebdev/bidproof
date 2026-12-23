import type { Metadata } from "next"
import { PackageIcon, TrendingDownIcon, UserIcon } from "lucide-react"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { PageHeader } from "@/components/shared/page-header"
import { Stat } from "@/components/shared/stat"
import { GiamGiaChart } from "@/features/charts/market-charts"
import { MarketTable } from "@/features/thi-truong/market-table"
import { duLieu } from "@/lib/data"
import { ngay, pt } from "@/lib/format"

export const metadata: Metadata = { title: "Thị trường" }

export default async function ThiTruongPage() {
  const d = await duLieu()
  const ds = d.ck.goi_tuong_tu
  const trung = ds.filter((g) => g.loai_gia === "trúng")
  const giam = trung.map((g) => g.giam_gia)
  const motNhaThau = ds.filter((g) => g.so_nha_thau === 1).length

  return (
    <>
      <PageHeader
        title="Thị trường"
        description={`Giá gói và giá nhà thầu của các gói số hóa tài liệu đã được báo chí đăng, tra ngày ${ngay(d.ck.ngay_tra)}.`}
      />

      <div className="grid grid-cols-2 gap-4 sm:grid-cols-3">
        <Stat icon={PackageIcon} tone="primary" label="Gói đã biết giá" value={ds.length} hint={`${trung.length} gói có giá trúng`} />
        <Stat
          icon={TrendingDownIcon}
          tone="info"
          label="Giảm khi trúng"
          value={giam.length ? `${pt(Math.min(...giam))} – ${pt(Math.max(...giam))}` : "Chưa rõ"}
          hint="Giá trúng so với giá gói"
        />
        <div className="col-span-2 sm:col-span-1">
          <Stat
            icon={UserIcon}
            tone="warning"
            label="Chỉ một nhà thầu"
            value={`${motNhaThau}/${ds.length}`}
            hint="Số gói có một nhà thầu"
          />
        </div>
      </div>

      <section className="flex flex-col gap-3">
        <h2 className="text-base font-semibold">Các gói tương tự</h2>
        <MarketTable rows={ds} />
      </section>

      <Card>
        <CardHeader>
          <CardTitle>Mức giảm so với giá gói</CardTitle>
          <CardDescription>Số gói ít và do báo chọn đăng, nên chỉ dùng để tham khảo.</CardDescription>
        </CardHeader>
        <CardContent>
          <GiamGiaChart
            rows={ds
              .map((g) => ({
                goi: g.goi,
                giamGia: g.giam_gia,
                trung: g.loai_gia === "trúng",
              }))
              .sort((a, b) => b.giamGia - a.giamGia)}
          />
        </CardContent>
      </Card>
    </>
  )
}
