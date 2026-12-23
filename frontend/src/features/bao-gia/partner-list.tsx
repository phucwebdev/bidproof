"use client"

import * as React from "react"

import { FilterBar, FilterSelect } from "@/components/shared/filter-bar"
import { PartnerCompare } from "@/features/bao-gia/partner-compare"
import type { DuLieu } from "@/lib/types"

/** Chọn hạng mục để xem bảng so báo giá của riêng hạng mục đó. */
export function PartnerList({ baoGia }: { baoGia: DuLieu["bao_gia"] }) {
  const [hangMuc, setHangMuc] = React.useState("")
  const ds = Object.entries(baoGia)
  return (
    <div className="flex flex-col gap-4">
      <FilterBar>
        <FilterSelect
          label="Hạng mục"
          value={hangMuc}
          onChange={setHangMuc}
          options={ds.map(([ten, d]) => ({ value: ten, label: ten, so: d.length }))}
          className="col-span-2"
        />
      </FilterBar>
      {ds
        .filter(([ten]) => !hangMuc || ten === hangMuc)
        .map(([ten, d]) => (
          <PartnerCompare key={ten} ten={ten} ds={d} />
        ))}
    </div>
  )
}
