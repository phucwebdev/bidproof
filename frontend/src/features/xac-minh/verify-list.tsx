"use client"

import * as React from "react"
import Link from "next/link"
import { ArrowRightIcon, ChevronRightIcon, CopyIcon } from "lucide-react"
import { toast } from "sonner"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card } from "@/components/ui/card"
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select"
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible"
import { FilterBar, FilterSelect, SearchInput, demLuaChon, khop } from "@/components/shared/filter-bar"
import { NoResults } from "@/components/shared/no-results"
import { TEN_TRANG } from "@/config/nav"
import { luuTrangThai } from "@/lib/actions"
import type { NghiVan } from "@/lib/types"

const TRANG_THAI = ["Chưa hỏi", "Đã hỏi", "Đã rõ"] as const
const MUC = ["Trước khi quyết định", "Hỏi thêm"] as const

const mucCua = (n: NghiVan) => (n.quan_trong ? MUC[0] : MUC[1])
// Khóa giống bản Jinja (data-viec) để trạng thái đã lưu giữ nguyên ý nghĩa.
const khoa = (n: NghiVan) => `${n.van_de} ${n.hoi_ai}`

const trangCua = (n: NghiVan) => TEN_TRANG[`/${n.trang}`] ?? n.trang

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
  const [muc, setMuc] = React.useState("")
  const [trangCan, setTrangCan] = React.useState("")
  const [trangThai, setTrangThai] = React.useState("")

  const ttCua = (n: NghiVan) => tt[khoa(n)] ?? TRANG_THAI[0]
  const loc = items.filter(
    (n) =>
      (!muc || mucCua(n) === muc) &&
      (!trangCan || trangCua(n) === trangCan) &&
      (!trangThai || ttCua(n) === trangThai) &&
      khop(`${n.van_de} ${n.can_cu} ${n.hoi_ai} ${n.cau_hoi}`, q),
  )

  return (
    <div className="flex flex-col gap-3">
      <FilterBar>
        <SearchInput value={q} onChange={setQ} placeholder="Vấn đề, người cần hỏi" />
        <FilterSelect label="Mức" value={muc} onChange={setMuc} options={demLuaChon(items, mucCua, MUC)} />
        <FilterSelect label="Thuộc phần" value={trangCan} onChange={setTrangCan} options={demLuaChon(items, trangCua)} />
        <FilterSelect label="Trạng thái" value={trangThai} onChange={setTrangThai} options={demLuaChon(items, ttCua, TRANG_THAI)} />
      </FilterBar>

      {loc.length === 0 ? (
        <NoResults
          what="điểm"
          onReset={() => {
            setQ("")
            setMuc("")
            setTrangCan("")
            setTrangThai("")
          }}
        />
      ) : (
        <Card className="py-0">
          <ul className="divide-y">
            {loc.map((n) => (
              <li key={n.ma}>
                <Collapsible defaultOpen={false}>
                  <div className="flex flex-col gap-2 px-4 py-2.5 sm:flex-row sm:items-center sm:gap-4">
                    <CollapsibleTrigger className="group/dong flex min-w-0 flex-1 items-start gap-2 text-left outline-none focus-visible:ring-2 focus-visible:ring-ring">
                      <ChevronRightIcon className="mt-0.5 size-4 shrink-0 text-muted-foreground transition-transform group-data-[state=open]/dong:rotate-90" />
                      <span className="flex min-w-0 flex-col gap-0.5">
                        <span className="text-sm font-medium text-pretty">{n.van_de}</span>
                        <span className="text-xs text-muted-foreground">Hỏi {n.hoi_ai}</span>
                      </span>
                    </CollapsibleTrigger>
                    <div className="flex shrink-0 items-center gap-3 pl-6 sm:pl-0">
                      {n.quan_trong && <Badge variant="warning">{MUC[0]}</Badge>}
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
                  </div>
                  <CollapsibleContent className="flex flex-col gap-3 border-t bg-muted/40 py-3 pr-4 pl-10 text-sm">
                    <p className="text-pretty">{n.can_cu}</p>
                    <p className="text-pretty">
                      <span className="font-medium">Câu hỏi: </span>
                      {n.cau_hoi}
                    </p>
                    <div className="flex flex-wrap items-center gap-2">
                      <Button variant="outline" size="sm" onClick={() => chep(n)}>
                        <CopyIcon data-icon="inline-start" />
                        Chép câu hỏi
                      </Button>
                      <Button variant="ghost" size="sm" asChild>
                        <Link href={`/${n.trang}`}>
                          Xem ở {trangCua(n)}
                          <ArrowRightIcon data-icon="inline-end" />
                        </Link>
                      </Button>
                    </div>
                  </CollapsibleContent>
                </Collapsible>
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
