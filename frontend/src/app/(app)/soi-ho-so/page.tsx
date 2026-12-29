import type { Metadata } from "next"
import { CircleAlertIcon, CircleDashedIcon, MessageCircleQuestionIcon, ShuffleIcon } from "lucide-react"

import { InfoTip } from "@/components/shared/info-tip"
import { PageHeader } from "@/components/shared/page-header"
import { Stat, StatGrid } from "@/components/shared/stat"
import { Card, CardHeader, CardTitle } from "@/components/ui/card"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { DirectorSummary } from "@/features/soi/director-summary"
import { SoiBoard } from "@/features/soi/soi-board"
import { layNguoiNhanViec } from "@/lib/api"
import { duLieu, soiGoi, toi } from "@/lib/data"
import { conNgay, ngay } from "@/lib/format"
import type { MauDiem } from "@/lib/types"
import { cookies } from "next/headers"
import { LOCALE_COOKIE, localeFrom, t as translate } from "@/lib/ngon-ngu"

export const metadata: Metadata = { title: "Soi hồ sơ" }

const MAU: MauDiem[] = ["do", "vang", "xam"]

export default async function SoiHoSoPage({ searchParams }: { searchParams: Promise<{ mau?: string; "tom-tat"?: string }> }) {
  const [d, soi, t, sp] = await Promise.all([duLieu(), soiGoi(), toi(), searchParams])
  const locale = localeFrom((await cookies()).get(LOCALE_COOKIE)?.value)
  const diem = soi?.diem ?? []
  const dem = (m: MauDiem) => diem.filter((x) => x.mau === m).length
  const conHoi = soi ? conNgay(soi.han_hoi) : 0
  const nguoi = t.quyen.includes("phan_cong") ? await layNguoiNhanViec(d.goi.ma) : []

  return (
    <>
      <PageHeader title={translate(locale, "review")}>
        <DirectorSummary
          defaultOpen={sp["tom-tat"] === "1"}
          goi={{ ten: d.goi.ten, ben: d.goi.ben_moi_thau, dong: ngay(d.goi.ngay_dong_thau) }}
          dat={d.dem["Đạt"]}
          tongYc={d.bang.length}
          tong={d.tong}
          giaGoi={d.nc.quy_mo.gia_goi}
          nghiGap={d.nghi_van.filter((n) => n.quan_trong).map((n) => n.van_de)}
          viec={d.bang
            .filter((r) => r.kq.ket_luan !== "Đạt")
            .sort((a, b) => a.han.localeCompare(b.han))
            .map((r) => ({ giay_to: r.yc.giay_to, ket_luan: r.kq.ket_luan, nguoi: r.yc.nguoi || "Chưa giao", han: ngay(r.han) }))}
        />
      </PageHeader>

      <StatGrid cot={4}>
        <Stat icon={CircleAlertIcon} tone={dem("do") ? "destructive" : "success"} label="Đang trượt" value={dem("do")} />
        <Stat
          icon={ShuffleIcon}
          tone="warning"
          label="Đổi là hỏng"
          value={dem("vang")}
          info="Hiện vẫn đạt, nhưng hỏng nếu bên mời thầu lùi ngày đóng thầu, tăng bảo lãnh hoặc thêm người."
        />
        <Stat icon={CircleDashedIcon} tone="info" label="Chưa rõ" value={dem("xam")} />
        <Stat
          icon={MessageCircleQuestionIcon}
          tone="primary"
          label="Hạn hỏi"
          value={!soi ? "Chưa rõ" : conHoi < 0 ? "Đã qua" : ngay(soi.han_hoi).slice(0, 5)}
          info="Gửi đề nghị làm rõ ít nhất 3 ngày làm việc trước ngày đóng thầu. Chưa trừ ngày nghỉ lễ."
        />
      </StatGrid>

      <SoiBoard
        diem={diem}
        maGoi={d.goi.ma}
        yeuCau={d.goi.yeu_cau}
        daLuu={d.trang_thai}
        nguoi={nguoi}
        duocGhi={t.quyen.includes("cap_nhat_viec")}
        mauDau={MAU.find((m) => m === sp.mau) ?? ""}
      />

      {d.nc.cau_hoi_chung.length > 0 && (
        <Card className="gap-0 pb-0">
          <CardHeader>
            <CardTitle>Câu hỏi chung</CardTitle>
          </CardHeader>
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>Câu hỏi</TableHead>
                <TableHead className="hidden md:table-cell">Hỏi ai</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              {d.nc.cau_hoi_chung.map((c) => (
                <TableRow key={c.cau_hoi}>
                  <TableCell className="align-top whitespace-normal">
                    <span>{c.cau_hoi}</span>
                    <InfoTip label={c.cau_hoi} className="ml-1">
                      {c.vi_sao}
                      <span className="text-muted-foreground md:hidden">Hỏi: {c.hoi_ai}</span>
                    </InfoTip>
                  </TableCell>
                  <TableCell className="hidden align-top whitespace-normal md:table-cell">{c.hoi_ai}</TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
      )}
    </>
  )
}
