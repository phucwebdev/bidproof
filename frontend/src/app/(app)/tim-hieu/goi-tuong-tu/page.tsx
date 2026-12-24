import type { Metadata } from "next"
import { ArrowDownUpIcon, CalendarIcon, PackageIcon, TrendingDownIcon } from "lucide-react"

import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { InfoTip } from "@/components/shared/info-tip"
import { Stat, StatGrid } from "@/components/shared/stat"
import { DanhSachThanh } from "@/features/charts/market-charts"
import { BangGoiTuongTu } from "@/features/goi-tuong-tu/bang-goi"
import { MarketTable } from "@/features/thi-truong/market-table"
import { TimHieuHeader } from "@/features/tim-hieu/header"
import { layThamMuu } from "@/lib/api"
import { duLieu } from "@/lib/data"
import { ngay, pt } from "@/lib/format"

export const metadata: Metadata = { title: "Gói tương tự" }

export default async function GoiTuongTuPage({ searchParams }: { searchParams: Promise<{ hinh_thuc?: string | string[]; bo?: string | string[] }> }) {
  const [d, p] = await Promise.all([duLieu(), searchParams])
  const mot = (v?: string | string[]) => (Array.isArray(v) ? v[0] : v)
  const t = await layThamMuu(d.goi.ma, d.sua_doi, { hinhThuc: mot(p.hinh_thuc), bo: mot(p.bo) })
  const s = t.tuong_tu
  const theoSo = s.theo_so_nha_thau.filter((n) => n.giua !== null)

  return (
    <>
      <TimHieuHeader
        dang="/tim-hieu/goi-tuong-tu"
        info="Gói cùng loại việc, cùng hình thức, giá từ một nửa đến gấp đôi. Ít hơn 10 gói thì nới dần. Chỉ định thầu không trộn với đấu thầu có cạnh tranh."
      />
      <StatGrid cot={4}>
        <Stat
          icon={PackageIcon}
          label="Gói đem tính"
          value={s.so_tinh === s.ds.length ? s.so_tinh : `${s.so_tinh}/${s.ds.length}`}
          info={s.noi_rong.length ? `Đã nới vì ít gói: ${s.noi_rong.join(", ").toLowerCase()}.` : undefined}
        />
        <Stat icon={TrendingDownIcon} tone="info" label="Giảm mức giữa" value={s.giua !== null ? pt(s.giua) : "Chưa rõ"} />
        <Stat
          icon={ArrowDownUpIcon}
          tone="warning"
          label="Khoảng giảm"
          value={s.p10 !== null && s.p90 !== null ? `${pt(s.p10)} – ${pt(s.p90)}` : "Chưa rõ"}
          info="Tám trong mười gói nằm trong khoảng này. Dưới 5 gói thì không nói khoảng."
        />
        <Stat icon={CalendarIcon} tone="success" label="Dữ liệu đến" value={t.den_ngay ? ngay(t.den_ngay).slice(3) : "Chưa có"} info={t.den_ngay ? `Gói mới nhất đăng ngày ${ngay(t.den_ngay)}.` : undefined} />
      </StatGrid>

      <BangGoiTuongTu rows={s.ds} hinhThuc={t.goi.hinh_thuc} dsHinhThuc={t.hinh_thuc} />

      {theoSo.length > 0 && (
        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-1">
              Giảm theo số nhà thầu
              <InfoTip label="Giảm theo số nhà thầu">Mức giữa của phần giảm so với giá gói, chia theo số nhà thầu nộp hồ sơ.</InfoTip>
            </CardTitle>
          </CardHeader>
          <CardContent>
            <DanhSachThanh
              label="Giảm theo số nhà thầu"
              items={theoSo.map((n) => ({ key: n.ten, label: `${n.ten} (${n.so_goi} gói)`, value: n.giua ?? 0, display: pt(n.giua ?? 0), noiBat: true }))}
            />
          </CardContent>
        </Card>
      )}

      <section className="flex flex-col gap-3">
        <h2 className="flex items-center gap-1 text-base font-semibold">
          Báo chí
          <InfoTip label="Báo chí">Giá do báo đăng, tra ngày {ngay(d.ck.ngay_tra)}. Số gói ít nên chỉ để tham khảo, không đưa vào phép tính ở trên.</InfoTip>
        </h2>
        <MarketTable rows={d.ck.goi_tuong_tu} />
      </section>
    </>
  )
}
