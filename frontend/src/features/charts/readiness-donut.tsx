"use client"

import { Label, Pie, PieChart } from "recharts"

import { ChartContainer, ChartTooltip, ChartTooltipContent, type ChartConfig } from "@/components/ui/chart"
import type { KetLuan } from "@/lib/types"

import { TooltipRow } from "./tooltip-row"

const KHOA: Record<KetLuan, string> = {
  "Đạt": "dat",
  "Cần người xem": "canXem",
  "Chưa kiểm được": "chuaKiem",
  "Thiếu": "thieu",
}

const config = {
  so: { label: "Yêu cầu" },
  dat: { label: "Đạt", color: "var(--success)" },
  canXem: { label: "Cần người xem", color: "var(--warning)" },
  chuaKiem: { label: "Chưa kiểm được", color: "var(--muted-foreground)" },
  thieu: { label: "Thiếu", color: "var(--destructive)" },
} satisfies ChartConfig

const THU_TU: KetLuan[] = ["Đạt", "Cần người xem", "Chưa kiểm được", "Thiếu"]

/** Donut số yêu cầu theo kết luận, giữa là phần trăm đã đạt. */
export function ReadinessDonut({ dem }: { dem: Record<KetLuan, number> }) {
  const data = THU_TU.filter((k) => dem[k] > 0).map((k) => ({ kl: KHOA[k], ten: k, so: dem[k], fill: `var(--color-${KHOA[k]})` }))
  const tong = THU_TU.reduce((s, k) => s + dem[k], 0)
  const phanTram = tong ? Math.round((100 * dem["Đạt"]) / tong) : 0

  return (
    <ChartContainer
      config={config}
      className="mx-auto aspect-auto! h-40 w-40 shrink-0"
      role="img"
      aria-label={`${phanTram}% yêu cầu đã đạt. ${THU_TU.map((k) => `${dem[k]} ${k}`).join(", ")}`}
    >
      <PieChart accessibilityLayer>
        <ChartTooltip
          cursor={false}
          content={
            <ChartTooltipContent
              hideLabel
              nameKey="kl"
              formatter={(value, _name, item) => (
                <TooltipRow color={item.payload.fill} name={item.payload.ten} value={`${value} yêu cầu`} />
              )}
            />
          }
        />
        <Pie data={data} dataKey="so" nameKey="kl" innerRadius="62%" outerRadius="95%" strokeWidth={2} stroke="var(--card)" paddingAngle={1}>
          <Label
            content={({ viewBox }) => {
              if (viewBox && "cx" in viewBox && "cy" in viewBox) {
                return (
                  <text x={viewBox.cx} y={viewBox.cy} textAnchor="middle" dominantBaseline="middle">
                    <tspan x={viewBox.cx} y={viewBox.cy} className="fill-foreground text-3xl font-semibold">
                      {phanTram}%
                    </tspan>
                    <tspan x={viewBox.cx} y={(viewBox.cy ?? 0) + 24} className="fill-muted-foreground text-xs">
                      đã đạt
                    </tspan>
                  </text>
                )
              }
              return null
            }}
          />
        </Pie>
      </PieChart>
    </ChartContainer>
  )
}
