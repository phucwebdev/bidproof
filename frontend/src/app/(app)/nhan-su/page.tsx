import type { Metadata } from "next"
import { UserMinusIcon, UserXIcon, UsersIcon } from "lucide-react"

import { Badge } from "@/components/ui/badge"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { PageHeader } from "@/components/shared/page-header"
import { Stat, StatGrid } from "@/components/shared/stat"
import { RoleSlots } from "@/features/nhan-su/role-slots"
import { ThemNhanSuActions } from "@/features/nhan-su/quan-ly-nhan-su"
import { StaffTable } from "@/features/nhan-su/staff-table"
import { layToi } from "@/lib/api"
import { duLieu } from "@/lib/data"

export const metadata: Metadata = { title: "Nhân sự" }

export default async function NhanSuPage({ searchParams }: { searchParams: Promise<{ q?: string }> }) {
  const [d, toi, { q }] = await Promise.all([duLieu(), layToi(), searchParams])
  const can = d.xep.dong.reduce((s, r) => s + r.can, 0)
  const chuaXep = d.xep.nguoi.filter((n) => !n.xep_vao && n.tinh_trang !== "Dự phòng").length
  const choPhepSua = Boolean(toi?.quyen.includes("sua_yeu_cau"))
  return (
    <>
      <PageHeader
        title="Nhân sự"
        info="Mỗi người chỉ tính cho một vai trò; chứng chỉ phải còn hạn đến ngày đóng thầu."
      >
        {choPhepSua && <ThemNhanSuActions />}
      </PageHeader>

      <StatGrid cot={3}>
        <Stat icon={UsersIcon} label="Cần" value={can} />
        <Stat
          icon={UserMinusIcon}
          tone={d.xep.tong_thieu > 0 ? "destructive" : "success"}
          label="Thiếu"
          value={d.xep.tong_thieu}
        />
        <Stat
          icon={UserXIcon}
          tone={chuaXep > 0 ? "warning" : "success"}
          label="Chưa xếp"
          value={chuaXep}
        />
      </StatGrid>

      <div className="grid items-start gap-6 xl:grid-cols-[minmax(0,1fr)_22rem]">
        <StaffTable key={q ?? ""} initialQ={q ?? ""} rows={d.xep.nguoi} vaiTro={[...Object.keys(d.goi.nhan_su_can), "Chưa xếp"]} />
        <Card className="gap-0 pb-0">
          <CardHeader>
            <CardTitle>Vai trò</CardTitle>
          </CardHeader>
          <CardContent className="px-0">
            <ul className="divide-y">
              {d.xep.dong.map((r) => (
                <li key={r.vai_tro} className="flex flex-col gap-2 px-4 py-3">
                  <div className="flex items-center justify-between gap-3">
                    <span className="text-sm font-medium">{r.vai_tro}</span>
                    <Badge variant={r.thieu > 0 ? "destructive" : "success"} className="so" aria-label={`Đã xếp ${r.co} trên ${r.can}`}>
                      {r.co}/{r.can}
                    </Badge>
                  </div>
                  <RoleSlots
                    vaiTro={r.vai_tro}
                    can={r.can}
                    nguoi={d.xep.nguoi
                      .filter((n) => n.xep_vao === r.vai_tro)
                      .map((n) => ({ ho_ten: n.nguoi.ho_ten, het_han: n.nguoi.chung_chi_het_han }))}
                  />
                </li>
              ))}
            </ul>
          </CardContent>
        </Card>
      </div>
    </>
  )
}
