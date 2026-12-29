import type { Metadata } from "next"
import Link from "next/link"
import { ArrowLeftIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { PageHeader } from "@/components/shared/page-header"
import { DuyetAiPanel } from "@/features/yeu-cau/duyet-ai-panel"
import { layAiNhap, layToi } from "@/lib/api"
import { duLieu } from "@/lib/data"

export const metadata: Metadata = { title: "Duyệt kết quả AI" }

export default async function DuyetAiPage() {
  const [d, toi] = await Promise.all([duLieu(), layToi()])
  if (!d) return <PageHeader title="Duyệt kết quả AI" />
  const ai = await layAiNhap(d.goi.ma)
  const choPhepSua = Boolean(toi?.quyen.includes("sua_yeu_cau"))

  return (
    <>
      <PageHeader title="Duyệt kết quả AI" info="Bên trái là danh sách dòng nháp, bên phải là trang gốc có tô nổi câu được trích.">
        <Button variant="outline" size="sm" asChild>
          <Link href="/yeu-cau">
            <ArrowLeftIcon data-icon="inline-start" />
            Quay lại Yêu cầu
          </Link>
        </Button>
      </PageHeader>
      {ai ? (
        <DuyetAiPanel
          maGoi={d.goi.ma}
          choPhepSua={choPhepSua}
          rows={ai.nhap}
          lanGoi={ai.lan_goi}
          conLuot={ai.con_luot_hom_nay}
          gioiHan={ai.gioi_han_ngay}
        />
      ) : (
        <div className="rounded-xl border bg-muted/20 p-6 text-sm text-muted-foreground">
          Không tải được danh sách nháp AI (cần kết nối Postgres).
        </div>
      )}
    </>
  )
}
