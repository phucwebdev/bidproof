import type { Metadata } from "next"
import { PackageIcon, TrendingDownIcon, UserIcon } from "lucide-react"

import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { PageHeader } from "@/components/shared/page-header"
import { InfoTip } from "@/components/shared/info-tip"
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
      <PageHeader title="Thị trường"
        info={`Giá lấy từ báo chí, tra ngày ${ngay(d.ck.ngay_tra)}. Số gói ít nên chỉ để tham khảo.`}
      />

      <div className="grid grid-cols-2 gap-4 sm:grid-cols-3">
        <Stat icon={PackageIcon} tone="primary" label="Gói" value={ds.length} />
        <Stat
          icon={TrendingDownIcon}
          tone="info"
          label="Giảm khi trúng"
          value={giam.length ? `${pt(Math.min(...giam))} – ${pt(Math.max(...giam))}` : "Chưa rõ"}
        />
        <div className="col-span-2 sm:col-span-1">
          <Stat
            icon={UserIcon}
            tone="warning"
            label="Một nhà thầu"
            value={`${motNhaThau}/${ds.length}`}
          />
        </div>
      </div>

      <MarketTable rows={ds} />

      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-1">
              Giảm so với giá gói
              <InfoTip label="Giảm so với giá gói">Số gói ít và do báo chọn đăng, nên chỉ dùng để tham khảo.</InfoTip>
            </CardTitle>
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
