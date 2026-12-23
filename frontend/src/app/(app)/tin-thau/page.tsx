import type { Metadata } from "next"
import { DatabaseIcon } from "lucide-react"

import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { PageHeader } from "@/components/shared/page-header"
import { LiveIndicator } from "@/features/tin-thau/live-indicator"
import { NewsList } from "@/features/tin-thau/news-list"
import { MuoiBonNgay, TheoTinh } from "@/features/tin-thau/side-panels"
import { TinStats } from "@/features/tin-thau/tin-stats"
import { TinThauProvider } from "@/features/tin-thau/tin-thau-context"
import { layThongKeTinThau, layTinThau } from "@/lib/api"
import { chuKy, chuoiTruyVan, laLinhVuc, laLoai, type BoLocTin } from "@/lib/tin-thau"

export const metadata: Metadata = { title: "Tin thầu toàn quốc" }
export const dynamic = "force-dynamic"

export default async function TinThauPage({ searchParams }: { searchParams: Promise<{ q?: string; loai?: string; linh_vuc?: string; tinh?: string }> }) {
  const sp = await searchParams
  const loc: BoLocTin = { q: (sp.q ?? "").slice(0, 200), loai: laLoai(sp.loai) ? sp.loai : "", linhVuc: laLinhVuc(sp.linh_vuc) ? sp.linh_vuc : "", tinh: sp.tinh ?? "" }
  const [thongKe, ds] = await Promise.all([layThongKeTinThau(), layTinThau(chuoiTruyVan(loc))])
  const dsTinh = thongKe.theo_tinh.flatMap((t) => (t.tinh ? [t.tinh] : []))
  if (loc.tinh && !dsTinh.includes(loc.tinh)) dsTinh.push(loc.tinh)

  return (
    <TinThauProvider thongKe={thongKe}>
      <PageHeader
        title="Tin thầu toàn quốc"
        description={`Tin trúng thầu, mời thầu và đấu giá từ Báo Đấu thầu (cơ quan của Bộ Tài chính), tự cập nhật khoảng mỗi ${chuKy(thongKe.chu_ky_giay)}.`}
      >
        {thongKe.co_csdl && <LiveIndicator />}
      </PageHeader>

      {!thongKe.co_csdl ? (
        <Empty className="border py-12">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <DatabaseIcon />
            </EmptyMedia>
            <EmptyTitle>Chưa nối cơ sở dữ liệu, chưa thu tin</EmptyTitle>
            <EmptyDescription>Máy chủ cần biến DATABASE_URL để thu và lưu tin thầu.</EmptyDescription>
          </EmptyHeader>
        </Empty>
      ) : (
        <>
          <TinStats />
          <div className="grid gap-6 xl:grid-cols-[minmax(0,1fr)_22rem] xl:items-start">
            <section className="flex min-w-0 flex-col gap-3" aria-labelledby="tin-moi">
              <h2 id="tin-moi" className="text-base font-semibold">
                Tin mới nhất
              </h2>
              <NewsList dau={ds} locDau={loc} dsTinh={dsTinh} bayGioDau={Date.now()} />
            </section>
            <div className="flex min-w-0 flex-col gap-6 md:grid md:grid-cols-2 xl:flex">
              <TheoTinh />
              <MuoiBonNgay />
            </div>
          </div>
        </>
      )}
    </TinThauProvider>
  )
}
