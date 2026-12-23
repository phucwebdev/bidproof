"use client"

import * as React from "react"
import Link from "next/link"
import { ArrowRightIcon, CopyIcon } from "lucide-react"
import { toast } from "sonner"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { FilterBar, FilterSelect, SearchInput, khop } from "@/components/shared/filter-bar"
import { NoResults } from "@/components/shared/no-results"
import { TEN_TRANG } from "@/config/nav"
import { luuTrangThai } from "@/lib/actions"
import type { NghiVan } from "@/lib/types"

const TRANG_THAI = ["Chưa hỏi", "Đã hỏi", "Đã rõ"] as const
const MUC = ["Trước khi quyết định", "Hỏi thêm"] as const

const mucCua = (n: NghiVan) => (n.quan_trong ? MUC[0] : MUC[1])
// Khóa giống bản Jinja (data-viec) để trạng thái đã lưu giữ nguyên ý nghĩa.
const khoa = (n: NghiVan) => `${n.van_de} ${n.hoi_ai}`

async function chep(n: NghiVan) {
  try {
    await navigator.clipboard.writeText(`${n.van_de}. ${n.can_cu}. ${n.cau_hoi}`)
    toast.success("Đã chép câu hỏi")
  } catch {
    toast.error("Không chép được")
  }
}

export function VerifyList({
  items,
  maGoi,
  daLuu,
}: {
  items: NghiVan[]
  maGoi: string
  /** Khóa nghi vấn -> trạng thái đã lưu ở backend. */
  daLuu: Record<string, string>
}) {
  const [tt, datLacQuan] = React.useOptimistic(daLuu, (p: Record<string, string>, [k, v]: [string, string]) => ({
    ...p,
    [k]: v,
  }))
  const [, startTransition] = React.useTransition()
  const doi = (n: NghiVan, v: string) =>
    startTransition(async () => {
      datLacQuan([khoa(n), v])
      const { loi } = await luuTrangThai(maGoi, khoa(n), v)
      if (loi) toast.error("Chưa lưu được trạng thái", { description: loi })
    })
  const [q, setQ] = React.useState("")
  const [muc, setMuc] = React.useState("tat-ca")
  const [trangThai, setTrangThai] = React.useState("")

  const ttCua = (n: NghiVan) => tt[khoa(n)] ?? TRANG_THAI[0]
  const dem = (m: string) => items.filter((n) => mucCua(n) === m).length
  const loc = items.filter(
    (n) =>
      (muc === "tat-ca" || mucCua(n) === muc) &&
      (!trangThai || ttCua(n) === trangThai) &&
      khop(`${n.van_de} ${n.can_cu} ${n.hoi_ai} ${n.cau_hoi}`, q),
  )

  return (
    <div className="flex flex-col gap-3">
      <div className="flex flex-col gap-3 xl:flex-row xl:items-center xl:justify-between">
        <Tabs className="-mx-4 min-w-0 overflow-x-auto px-4 [scrollbar-width:none] sm:mx-0 sm:px-0" value={muc} onValueChange={setMuc}>
          <TabsList aria-label="Mức" className="w-max">
            <TabsTrigger value="tat-ca">
              Tất cả <span className="so text-muted-foreground">{items.length}</span>
            </TabsTrigger>
            {MUC.map((m) => (
              <TabsTrigger key={m} value={m}>
                {m} <span className="so text-muted-foreground">{dem(m)}</span>
              </TabsTrigger>
            ))}
          </TabsList>
        </Tabs>
        <div className="xl:w-[34rem] xl:shrink-0">
          <FilterBar>
            <SearchInput value={q} onChange={setQ} placeholder="Vấn đề, người cần hỏi" />
            <FilterSelect label="Trạng thái" value={trangThai} onChange={setTrangThai} options={[...TRANG_THAI]} />
          </FilterBar>
        </div>
      </div>

      {loc.length === 0 ? (
        <NoResults
          what="điểm"
          onReset={() => {
            setQ("")
            setMuc("tat-ca")
            setTrangThai("")
          }}
        />
      ) : (
        <Card className="py-0">
          <ul className="divide-y">
            {loc.map((n) => (
              <li key={n.ma} className="flex flex-col gap-3 p-4">
                <div className="flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
                  <div className="flex min-w-0 flex-col gap-1">
                    {muc === "tat-ca" && (
                      <Badge variant={n.quan_trong ? "warning" : "outline"} className="mb-1">
                        {mucCua(n)}
                      </Badge>
                    )}
                    <h3 className="text-[15px] leading-snug font-medium text-pretty">{n.van_de}</h3>
                    <p className="text-sm text-pretty text-muted-foreground">{n.can_cu}</p>
                  </div>
                  <Select value={ttCua(n)} onValueChange={(v) => doi(n, v)}>
                    <SelectTrigger size="sm" aria-label={`Trạng thái: ${n.van_de}`} className="w-32 shrink-0">
                      <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                      <SelectGroup>
                        {TRANG_THAI.map((t) => (
                          <SelectItem key={t} value={t}>
                            {t}
                          </SelectItem>
                        ))}
                      </SelectGroup>
                    </SelectContent>
                  </Select>
                </div>
                <div className="rounded-lg bg-muted/50 px-3 py-2.5 text-sm">
                  <div className="font-medium">Hỏi {n.hoi_ai}</div>
                  <p className="text-pretty text-muted-foreground">{n.cau_hoi}</p>
                </div>
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <Button variant="link" size="sm" className="h-8 px-0" asChild>
                    <Link href={`/${n.trang}`}>
                      Xem ở {TEN_TRANG[`/${n.trang}`] ?? n.trang}
                      <ArrowRightIcon data-icon="inline-end" />
                    </Link>
                  </Button>
                  <Button variant="outline" size="sm" onClick={() => chep(n)}>
                    <CopyIcon data-icon="inline-start" />
                    Chép câu hỏi
                  </Button>
                </div>
              </li>
            ))}
          </ul>
        </Card>
      )}
      <p className="text-xs text-muted-foreground">
        Hiển thị {loc.length}/{items.length} điểm.
      </p>
    </div>
  )
}
