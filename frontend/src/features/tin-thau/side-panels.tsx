"use client"

import { Bar, BarChart, Cell, XAxis } from "recharts"

import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { ChartContainer, ChartTooltip, ChartTooltipContent, type ChartConfig } from "@/components/ui/chart"
import { InfoTip } from "@/components/shared/info-tip"
import { DanhSachThanh } from "@/features/charts/market-charts"
import { TooltipRow } from "@/features/charts/tooltip-row"
import { so, ty } from "@/lib/format"

import { useTinThau } from "./tin-thau-context"

export function TheoTinh() {
  const { thongKe } = useTinThau()
  const rows = thongKe.theo_tinh.filter((t): t is typeof t & { tinh: string } => t.tinh != null).slice(0, 10)
  return (
    <Card>
      <CardHeader>
        <CardTitle className="flex items-center gap-1">
              Theo tỉnh
              <InfoTip label="Theo tỉnh">Số tin và tổng giá trị máy tách được từ tin trúng thầu, mời thầu, chỉ định.</InfoTip>
            </CardTitle>
      </CardHeader>
      <CardContent>
        {rows.length ? (
          <DanhSachThanh
            xepDoc
            label="Số tin theo tỉnh"
            items={rows.map((t, i) => ({
              key: t.tinh,
              noiBat: i === 0,
              label: t.tinh,
              value: t.so,
              display: (
                <>
                  <span className="font-medium text-foreground">{so(t.so)}</span>
                  {t.tong_gia_tri > 0 && <span> · {ty(t.tong_gia_tri)}</span>}
                </>
              ),
            }))}
          />
        ) : (
          <p className="text-sm text-muted-foreground">Chưa tách được tỉnh nào.</p>
        )}
      </CardContent>
    </Card>
  )
}

const config = { so: { label: "Tin", color: "var(--chart-2)" } } satisfies ChartConfig

export function MuoiBonNgay() {
  const { thongKe } = useTinThau()
  const rows = thongKe.theo_ngay.map((d, i, a) => {
    const [, m, ng] = d.ngay.split("-")
    return { ...d, nhan: `${ng}/${m}`, homNay: i === a.length - 1 }
  })
  const tong = rows.reduce((s, r) => s + r.so, 0)
  return (
    <Card>
      <CardHeader>
        <CardTitle>14 ngày qua</CardTitle>
      </CardHeader>
      <CardContent>
        <ChartContainer
          config={config}
          className="aspect-auto h-40 w-full"
          role="img"
          aria-label={`${so(tong)} tin trong 14 ngày. ${rows.map((r) => `${r.nhan}: ${r.so}`).join(", ")}`}
        >
          <BarChart accessibilityLayer data={rows} margin={{ top: 4, left: 0, right: 0, bottom: 0 }}>
            <XAxis dataKey="nhan" tickLine={false} axisLine={false} interval="preserveStartEnd" minTickGap={12} fontSize={11} />
            <ChartTooltip
              cursor={false}
              content={
                <ChartTooltipContent
                  labelFormatter={(_, p) => p?.[0]?.payload?.nhan}
                  formatter={(value) => <TooltipRow color="var(--chart-2)" name="Số tin" value={String(value)} />}
                />
              }
            />
            <Bar dataKey="so" radius={3} minPointSize={2}>
              {rows.map((r) => (
                <Cell key={r.ngay} fill={r.homNay ? "var(--primary)" : "var(--chart-2)"} />
              ))}
            </Bar>
          </BarChart>
        </ChartContainer>
      </CardContent>
    </Card>
  )
}
