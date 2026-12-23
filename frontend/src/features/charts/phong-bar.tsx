"use client"

import { Bar, BarChart, CartesianGrid, LabelList, XAxis, YAxis } from "recharts"

import { ChartContainer, ChartTooltip, ChartTooltipContent, type ChartConfig } from "@/components/ui/chart"

import { TooltipRow } from "./tooltip-row"

const config = { so: { label: "Việc chưa đạt", color: "var(--chart-1)" } } satisfies ChartConfig

/** Thanh ngang: số việc chưa đạt của từng phòng. */
export function PhongBar({ rows }: { rows: { phong: string; so: number }[] }) {
  return (
    <ChartContainer config={config} className="aspect-auto w-full" style={{ height: Math.max(120, rows.length * 36 + 24) }}>
      <BarChart accessibilityLayer data={rows} layout="vertical" margin={{ left: 0, right: 28 }}>
        <CartesianGrid horizontal={false} />
        <XAxis type="number" dataKey="so" allowDecimals={false} hide />
        <YAxis type="category" dataKey="phong" tickLine={false} axisLine={false} width={84} />
        <ChartTooltip
          cursor={false}
          content={
            <ChartTooltipContent
              formatter={(value) => <TooltipRow color="var(--color-so)" name="Việc chưa đạt" value={String(value)} />}
            />
          }
        />
        <Bar dataKey="so" fill="var(--color-so)" radius={4} barSize={20}>
          <LabelList dataKey="so" position="right" className="fill-foreground" fontSize={12} />
        </Bar>
      </BarChart>
    </ChartContainer>
  )
}
