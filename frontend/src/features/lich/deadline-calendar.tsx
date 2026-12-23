"use client"

import * as React from "react"
import Link from "next/link"
import { ArrowRightIcon, CalendarX2Icon, FlagIcon } from "lucide-react"
import { vi } from "react-day-picker/locale"

import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Calendar, CalendarDayButton } from "@/components/ui/calendar"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group"
import { NoResults } from "@/components/shared/no-results"
import { StatusBadge } from "@/components/shared/status-badge"
import { ngay } from "@/lib/format"
import { cn } from "@/lib/utils"

import { LOAI_MOC, type LoaiMoc, type Moc } from "./moc"

// Màu chấm theo loại mốc, chỉ dùng token màu.
const CHAM: Record<LoaiMoc, string> = {
  "Đóng thầu": "bg-primary",
  Việc: "bg-destructive",
  "Báo giá": "bg-warning",
  "Giấy tờ": "bg-info",
  "Chứng chỉ": "bg-success",
}

const BADGE: Record<Exclude<LoaiMoc, "Việc">, "default" | "outline" | "secondary"> = {
  "Đóng thầu": "default",
  "Báo giá": "outline",
  "Giấy tờ": "secondary",
  "Chứng chỉ": "outline",
}

const toIso = (d: Date) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`
const toDate = (iso: string) => {
  const [y, m, d] = iso.split("-").map(Number)
  return new Date(y, m - 1, d)
}
const thangCua = (iso: string) => `Tháng ${iso.slice(5, 7)}/${iso.slice(0, 4)}`

function ConLai({ con, className }: { con: number; className?: string }) {
  return (
    <span className={cn("so text-xs", con < 0 ? "font-medium text-destructive" : con <= 7 ? "font-medium text-warning" : "text-muted-foreground", className)}>
      {con < 0 ? `Quá hạn ${-con} ngày` : con === 0 ? "Hôm nay" : `còn ${con} ngày`}
    </span>
  )
}

function LoaiBadge({ m }: { m: Moc }) {
  if (m.loai === "Việc" && m.ketLuan) return <StatusBadge value={m.ketLuan} />
  if (m.loai === "Đóng thầu")
    return (
      <Badge>
        <FlagIcon data-icon="inline-start" />
        Đóng thầu
      </Badge>
    )
  return <Badge variant={BADGE[m.loai as Exclude<LoaiMoc, "Việc">]}>{m.loai}</Badge>
}

function MocCard({ m, compact = false }: { m: Moc; compact?: boolean }) {
  const dong = m.loai === "Đóng thầu"
  return (
    <div className={cn("flex items-center gap-2 rounded-lg border bg-card p-3 sm:gap-4", dong && "border-primary bg-primary/5 ring-1 ring-primary")}>
      <div className="flex min-w-0 flex-1 flex-col gap-2 sm:flex-row sm:items-center sm:gap-4">
        {!compact && (
          <div className="flex shrink-0 items-baseline gap-2 sm:w-24 sm:flex-col sm:gap-0.5">
            <span className="so text-sm font-semibold">{ngay(m.ngay)}</span>
            <ConLai con={m.con} />
          </div>
        )}
        <div className="flex min-w-0 flex-1 flex-col gap-1">
          <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
            <LoaiBadge m={m} />
            <span className="min-w-0 text-sm font-medium text-pretty">{m.tieuDe}</span>
          </div>
          <p className="truncate text-xs text-muted-foreground">
            {m.phu}
            {compact && (
              <>
                {" · "}
                <ConLai con={m.con} />
              </>
            )}
          </p>
        </div>
      </div>
      <Button variant="ghost" size="sm" asChild className="shrink-0">
        <Link href={m.href} aria-label={`Mở ${m.tieuDe}`}>
          <span className="hidden sm:inline">Mở</span>
          <ArrowRightIcon data-icon="inline-end" />
        </Link>
      </Button>
    </div>
  )
}

function DongThoiGian({ moc, homNay }: { moc: Moc[]; homNay: string }) {
  const nhom = React.useMemo(() => {
    const out: { thang: string; ds: Moc[] }[] = []
    for (const m of moc) {
      const t = thangCua(m.ngay)
      if (out.at(-1)?.thang !== t) out.push({ thang: t, ds: [] })
      out.at(-1)!.ds.push(m)
    }
    return out
  }, [moc])
  // Vạch "Hôm nay" đặt trước mốc đầu tiên chưa qua.
  const dauTien = moc.find((m) => m.con >= 0)?.id

  return (
    <div className="flex flex-col gap-8">
      {nhom.map((g) => (
        <section key={g.thang} className="flex flex-col gap-3">
          <h2 className="text-sm font-semibold">{g.thang}</h2>
          <ol className="relative flex flex-col gap-3 before:absolute before:inset-y-3 before:left-[7px] before:w-px before:bg-border">
            {g.ds.map((m) => (
              <React.Fragment key={m.id}>
                {m.id === dauTien && (
                  <li className="relative flex items-center gap-2 pl-7" aria-label="Hôm nay">
                    <span className="absolute left-[3px] size-[9px] rounded-full bg-foreground" />
                    <span className="text-xs font-medium">Hôm nay · {ngay(homNay)}</span>
                    <span className="h-px flex-1 bg-foreground/20" />
                  </li>
                )}
                <li className="relative pl-7">
                  <span
                    aria-hidden
                    className={cn(
                      "absolute top-4 left-0 size-[15px] rounded-full border-[3px] border-background ring-1 ring-border",
                      CHAM[m.loai],
                      m.loai === "Đóng thầu" && "ring-2 ring-primary",
                      m.con < 0 && "opacity-50",
                    )}
                  />
                  <MocCard m={m} />
                </li>
              </React.Fragment>
            ))}
          </ol>
        </section>
      ))}
    </div>
  )
}

function LichThang({ moc, homNay }: { moc: Moc[]; homNay: string }) {
  const theoNgay = React.useMemo(() => {
    const map = new Map<string, Moc[]>()
    for (const m of moc) map.set(m.ngay, [...(map.get(m.ngay) ?? []), m])
    return map
  }, [moc])
  const sapToi = moc.find((m) => m.ngay >= homNay) ?? moc.at(-1)
  const [chon, setChon] = React.useState<Date | undefined>(sapToi ? toDate(sapToi.ngay) : undefined)
  const [thang, setThang] = React.useState<Date>(sapToi ? toDate(sapToi.ngay) : toDate(homNay))

  const ngayCoMoc = React.useMemo(() => [...theoNgay.keys()].map(toDate), [theoNgay])
  const ngayDong = React.useMemo(() => moc.filter((m) => m.loai === "Đóng thầu").map((m) => toDate(m.ngay)), [moc])

  const isoChon = chon ? toIso(chon) : null
  const dsChon = isoChon ? (theoNgay.get(isoChon) ?? []) : []

  return (
    <div className="grid gap-4 lg:grid-cols-[auto_1fr]">
      <Card size="sm" className="lg:w-[22rem]">
        <CardContent>
          <Calendar
            mode="single"
            selected={chon}
            onSelect={setChon}
            month={thang}
            onMonthChange={setThang}
            locale={vi}
            formatters={{
              formatCaption: (d) => `Tháng ${String(d.getMonth() + 1).padStart(2, "0")}/${d.getFullYear()}`,
            }}
            className="w-full p-0 [--cell-size:--spacing(10)]"
            classNames={{ root: "w-full" }}
            modifiers={{ coMoc: ngayCoMoc, dongThau: ngayDong }}
            modifiersClassNames={{
              coMoc: "[&>button]:font-semibold",
              dongThau: "[&>button]:ring-2 [&>button]:ring-primary [&>button]:ring-inset",
            }}
            components={{
              DayButton: ({ children, ...props }) => {
                const loai = [...new Set((theoNgay.get(toIso(props.day.date)) ?? []).map((m) => m.loai))]
                return (
                  <CalendarDayButton locale={vi} {...props}>
                    {children}
                    <span aria-hidden className="flex h-1 gap-0.5">
                      {loai.slice(0, 3).map((l) => (
                        <span key={l} className={cn("size-1 rounded-full", CHAM[l], props.modifiers.selected && "bg-primary-foreground")} />
                      ))}
                    </span>
                  </CalendarDayButton>
                )
              },
            }}
          />
        </CardContent>
      </Card>

      <Card size="sm">
        <CardHeader>
          <CardTitle className="so">
            {chon
              ? chon.toLocaleDateString("vi-VN", {
                  weekday: "long",
                  day: "2-digit",
                  month: "2-digit",
                  year: "numeric",
                })
              : "Chưa chọn ngày"}
          </CardTitle>
          <CardDescription>{chon ? `${dsChon.length} mốc trong ngày` : "Chọn một ngày trên lịch để xem các mốc."}</CardDescription>
        </CardHeader>
        <CardContent>
          {dsChon.length ? (
            <ul className="flex flex-col gap-2">
              {dsChon.map((m) => (
                <li key={m.id}>
                  <MocCard m={m} compact />
                </li>
              ))}
            </ul>
          ) : (
            <Empty className="border py-8">
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <CalendarX2Icon />
                </EmptyMedia>
                <EmptyTitle>Không có mốc nào</EmptyTitle>
                <EmptyDescription>Ngày có mốc được đánh dấu bằng chấm màu dưới số ngày.</EmptyDescription>
              </EmptyHeader>
            </Empty>
          )}
        </CardContent>
      </Card>
    </div>
  )
}

export function DeadlineCalendar({ moc, homNay }: { moc: Moc[]; homNay: string }) {
  const [loai, setLoai] = React.useState<string[]>([...LOAI_MOC])
  const loc = moc.filter((m) => loai.includes(m.loai))
  const dem = (l: LoaiMoc) => moc.filter((m) => m.loai === l).length

  return (
    <Tabs defaultValue="dong-thoi-gian" className="gap-4">
      <div className="flex flex-col gap-3 lg:flex-row lg:items-center lg:justify-between">
        <TabsList>
          <TabsTrigger value="dong-thoi-gian">Dòng thời gian</TabsTrigger>
          <TabsTrigger value="lich-thang">Lịch tháng</TabsTrigger>
        </TabsList>
        <div className="-mx-4 min-w-0 overflow-x-auto px-4 [scrollbar-width:none] sm:mx-0 sm:px-0">
          <ToggleGroup type="multiple" variant="outline" size="sm" value={loai} onValueChange={setLoai} aria-label="Lọc loại mốc" className="w-max">
            {LOAI_MOC.map((l) => (
              <ToggleGroupItem key={l} value={l} aria-label={l}>
                <span aria-hidden className={cn("size-2 rounded-full", CHAM[l])} />
                {l}
                <span className="so text-muted-foreground">{dem(l)}</span>
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
        </div>
      </div>

      {loc.length === 0 ? (
        <NoResults what="mốc" onReset={() => setLoai([...LOAI_MOC])} />
      ) : (
        <>
          <TabsContent value="dong-thoi-gian">
            <DongThoiGian moc={loc} homNay={homNay} />
          </TabsContent>
          <TabsContent value="lich-thang">
            <LichThang moc={loc} homNay={homNay} />
          </TabsContent>
        </>
      )}
    </Tabs>
  )
}
