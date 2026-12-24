import type { Metadata } from "next"
import { CalendarIcon, FlagIcon, LandmarkIcon, UsersIcon } from "lucide-react"

import { Empty, EmptyHeader, EmptyTitle } from "@/components/ui/empty"
import { Stat, StatGrid } from "@/components/shared/stat"
import { BangDoiThu } from "@/features/doi-thu/bang-doi-thu"
import { TimHieuHeader } from "@/features/tim-hieu/header"
import { layThamMuu } from "@/lib/api"
import { duLieu } from "@/lib/data"
import { ngay } from "@/lib/format"

export const metadata: Metadata = { title: "Đối thủ" }

export default async function DoiThuPage() {
  const d = await duLieu()
  const t = await layThamMuu(d.goi.ma, d.sua_doi)
  const ds = t.doi_thu?.ds ?? []
  return (
    <>
      <TimHieuHeader
        dang="/tim-hieu/doi-thu"
        info="Xếp theo các gói từng trúng: cùng bên mời thầu, cùng tỉnh, cùng loại việc, giá gần nhau. Đây là bên có khả năng dự, chưa chắc sẽ dự. Dữ liệu chỉ có bên trúng nên không tính được tỷ lệ thắng."
      />
      {ds.length ? (
        <>
          <StatGrid cot={4}>
            <Stat icon={UsersIcon} label="Nhà thầu" value={t.doi_thu!.tong} info="Số nhà thầu từng trúng gói cùng nghề. Bảng dưới hiện 20 tên đầu và các tên đã đánh dấu." />
            <Stat icon={LandmarkIcon} tone="warning" label="Từng trúng" value={ds.filter((n) => n.cung_ben > 0).length} info="Từng trúng gói của chính bên mời thầu này." />
            <Stat icon={FlagIcon} tone="info" label="Đã đánh dấu" value={ds.filter((n) => n.danh_dau === "doi_thu").length} />
            <Stat icon={CalendarIcon} tone="success" label="Dữ liệu đến" value={t.den_ngay ? ngay(t.den_ngay).slice(3) : "Chưa có"} info={`Gói mới nhất đăng ngày ${ngay(t.den_ngay)}.`} />
          </StatGrid>
          <BangDoiThu rows={ds} minh={t.doi_thu!.minh} maGoi={d.goi.ma} sua={t.sua} />
        </>
      ) : (
        <Empty className="border py-10">
          <EmptyHeader>
            <EmptyTitle>Chưa có gói nào cùng nghề để so</EmptyTitle>
          </EmptyHeader>
        </Empty>
      )}
    </>
  )
}
