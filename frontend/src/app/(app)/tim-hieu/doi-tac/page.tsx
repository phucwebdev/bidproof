import type { Metadata } from "next"

import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { InfoTip } from "@/components/shared/info-tip"
import { BaoGia } from "@/features/doi-tac/bao-gia"
import { DuTru } from "@/features/doi-tac/du-tru"
import { BaPhuongAn } from "@/features/doi-tac/phuong-an"
import { ChoCanBu, UngVienDoiTac } from "@/features/doi-tac/ung-vien"
import { TimHieuHeader } from "@/features/tim-hieu/header"
import { layThamMuu } from "@/lib/api"
import { duLieu } from "@/lib/data"

export const metadata: Metadata = { title: "Đối tác và dự trù" }

const XEM = { "phuong-an": "Phương án", "du-tru": "Dự trù", "bao-gia": "Báo giá" }

export default async function DoiTacPage({ searchParams }: { searchParams: Promise<{ xem?: string | string[] }> }) {
  const [d, p] = await Promise.all([duLieu(), searchParams])
  const t = await layThamMuu(d.goi.ma, d.sua_doi)
  const dt = t.doi_tac
  const xem = typeof p.xem === "string" && p.xem in XEM ? p.xem : "phuong-an"
  return (
    <>
      <TimHieuHeader dang="/tim-hieu/doi-tac" />
      {/* key: đổi địa chỉ thì mở đúng phần, dù đang ở sẵn trang này. */}
      <Tabs key={xem} defaultValue={xem} className="gap-6">
        <TabsList>
          {Object.entries(XEM).map(([ma, ten]) => (
            <TabsTrigger key={ma} value={ma}>
              {ten}
            </TabsTrigger>
          ))}
        </TabsList>
        <TabsContent value="phuong-an" className="flex flex-col gap-6">
          {dt && (
            <>
              <section className="flex flex-col gap-3">
                <h2 className="flex items-center gap-1 text-base font-semibold">
                  Còn lại theo mức giá
                  <InfoTip label="Còn lại theo mức giá">
                    Phần hợp đồng của mình trừ chi phí của mình, đã gồm dự phòng {d.nc.du_phong_phan_tram}%. Chưa trừ chi phí quản lý, thuế thu nhập và lãi vay, nên không phải là lãi. Mức giữa và cạnh tranh gắt lấy từ các gói tương tự.
                  </InfoTip>
                </h2>
                <BaPhuongAn
                  ds={dt.phuong_an}
                  mucGia={dt.muc_gia}
                  hangMuc={d.du_tru.map((r) => ({ ten: r.hang_muc.ten, don_vi: r.hang_muc.don_vi }))}
                  goiY={dt.ung_vien.map((n) => n.ten)}
                  maGoi={d.goi.ma}
                  sua={t.sua}
                />
              </section>
              <UngVienDoiTac dt={dt} minh={t.doi_thu?.minh ?? null} maGoi={d.goi.ma} sua={t.sua} />
              {dt.thieu.length > 0 && <ChoCanBu thieu={dt.thieu} />}
            </>
          )}
        </TabsContent>
        <TabsContent value="du-tru">
          <DuTru d={d} />
        </TabsContent>
        <TabsContent value="bao-gia">
          <BaoGia d={d} />
        </TabsContent>
      </Tabs>
    </>
  )
}
