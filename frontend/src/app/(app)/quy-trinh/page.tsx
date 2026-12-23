import type { Metadata } from "next"

import { PageHeader } from "@/components/shared/page-header"
import { BangGiaoViec } from "@/features/quy-trinh/bang-giao-viec"
import { CacBuoc } from "@/features/quy-trinh/cac-buoc"
import { NhatKy } from "@/features/quy-trinh/nhat-ky"
import { ThanhVienGoi } from "@/features/quy-trinh/thanh-vien-goi"
import { layNguoiDung, layQuyTrinh, layVaiTro } from "@/lib/api"
import { duLieu, toi } from "@/lib/data"

export const metadata: Metadata = { title: "Quy trình" }

export default async function QuyTrinhPage() {
  const [d, t] = await Promise.all([duLieu(), toi()])
  const giao = t.quyen.includes("phan_cong")
  const [q, bang, nguoi] = await Promise.all([layQuyTrinh(d.goi.ma), layVaiTro(), giao ? layNguoiDung() : []])
  const chonDuoc = nguoi.filter((n) => !n.khoa && n.vai_tro !== "quan_tri")
  const dangLam = !["da_nop", "trung_thau", "truot", "bo"].includes(q.buoc)

  return (
    <>
      <PageHeader title="Quy trình" description={`${d.goi.ten}: đang ở bước ${q.ten_buoc}. Mỗi bước có người làm riêng và được ghi lại.`} />
      <CacBuoc q={q} />
      <BangGiaoViec
        ma={q.ma}
        rows={d.goi.yeu_cau}
        nguoi={giao && dangLam ? chonDuoc : []}
        phong={bang?.phong ?? []}
        suaDuoc={q.buoc === "doc_yeu_cau" && t.quyen.includes("sua_yeu_cau")}
      />
      <div className="grid gap-6 xl:grid-cols-[1fr_22rem]">
        <NhatKy ds={q.nhat_ky} xemDuoc={t.quyen.includes("xem_ca_ho_so")} />
        <ThanhVienGoi ma={q.ma} ds={q.thanh_vien} nguoi={giao ? chonDuoc : null} />
      </div>
    </>
  )
}
