import type { Metadata } from "next"

import { PageHeader } from "@/components/shared/page-header"
import { AskSheet } from "@/features/yeu-cau/ask-panel"
import { RequirementsTable } from "@/features/yeu-cau/requirements-table"
import { layHoiDap } from "@/lib/api"
import { duLieu } from "@/lib/data"

export const metadata: Metadata = { title: "Yêu cầu" }

export default async function YeuCauPage({ searchParams }: { searchParams: Promise<{ kl?: string; ma?: string }> }) {
  const [d, hoiDap, { kl, ma }] = await Promise.all([duLieu(), layHoiDap(), searchParams])
  return (
    <>
      <PageHeader title="Yêu cầu">
        {hoiDap.length > 0 && <AskSheet items={hoiDap} />}
      </PageHeader>
      <RequirementsTable
        key={`${kl ?? ""}|${ma ?? ""}`}
        rows={d.bang}
        initialKl={kl ?? ""}
        initialMa={ma ?? ""}
      />
    </>
  )
}
