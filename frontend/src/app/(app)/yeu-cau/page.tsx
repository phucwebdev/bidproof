import type { Metadata } from "next"

import { PageHeader } from "@/components/shared/page-header"
import { AskSheet } from "@/features/yeu-cau/ask-panel"
import { YeuCauClient } from "@/features/yeu-cau/yeu-cau-client"
import { layAiTrangThai, layHoiDap, layToi } from "@/lib/api"
import { duLieu } from "@/lib/data"

export const metadata: Metadata = { title: "Yêu cầu" }

export default async function YeuCauPage({ searchParams }: { searchParams: Promise<{ kl?: string; ma?: string }> }) {
  const [d, hoiDap, toi, aiStatus, { kl, ma }] = await Promise.all([duLieu(), layHoiDap(), layToi(), layAiTrangThai(), searchParams])
  if (!d) return <PageHeader title="Yêu cầu" />
  const choPhepTai = Boolean(toi?.quyen.includes("sua_yeu_cau"))
  return (
    <>
      <PageHeader title="Yêu cầu" info="Bấm số trang để mở đúng trang trong hồ sơ mời thầu gốc.">
        {hoiDap.length > 0 && <AskSheet items={hoiDap} />}
      </PageHeader>
      <YeuCauClient
        maGoi={d.goi.ma}
        choPhepTai={choPhepTai}
        aiSanSang={Boolean(aiStatus?.san_sang)}
        aiCheDo={aiStatus?.che_do ?? "tat"}
        rows={d.bang}
        initialKl={kl ?? ""}
        initialMa={ma ?? ""}
      />
    </>
  )
}
