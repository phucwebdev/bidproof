"use client"

import * as React from "react"
import Link from "next/link"
import { SparklesIcon, UploadIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { HoSoMoiThauSheet } from "@/features/yeu-cau/ho-so-moi-thau"
import { RequirementsTable } from "@/features/yeu-cau/requirements-table"
import type { DongYeuCau } from "@/lib/types"

export function YeuCauClient({
  maGoi,
  choPhepTai,
  aiSanSang,
  aiCheDo,
  rows,
  initialKl,
  initialMa,
}: {
  maGoi: string
  choPhepTai: boolean
  aiSanSang: boolean
  aiCheDo: string
  rows: DongYeuCau[]
  initialKl: string
  initialMa: string
}) {
  const [moTep, setMoTep] = React.useState(false)
  const [trangMo, setTrangMo] = React.useState<number | undefined>(undefined)

  const moTrang = (trang: number) => {
    setTrangMo(trang)
    setMoTep(true)
  }

  return (
    <div className="flex flex-col gap-4">
      <div className="flex flex-wrap justify-end gap-2">
        <Button
          variant="outline"
          size="sm"
          onClick={() => {
            setTrangMo(undefined)
            setMoTep(true)
          }}
        >
          <UploadIcon data-icon="inline-start" />
          Hồ sơ mời thầu
        </Button>
        <Button variant="outline" size="sm" asChild>
          <Link href="/yeu-cau/duyet-ai">
            <SparklesIcon data-icon="inline-start" />
            Duyệt kết quả AI
          </Link>
        </Button>
      </div>

      <RequirementsTable
        key={`${initialKl}|${initialMa}`}
        rows={rows}
        initialKl={initialKl}
        initialMa={initialMa}
        onOpenPage={moTrang}
      />

      <HoSoMoiThauSheet
        maGoi={maGoi}
        choPhepTai={choPhepTai}
        open={moTep}
        onOpenChange={setMoTep}
        initialTrang={trangMo}
        aiSanSang={aiSanSang}
        aiCheDo={aiCheDo}
      />
    </div>
  )
}
