"use client"

import * as React from "react"
import { toast } from "sonner"

import { Field, FieldLabel } from "@/components/ui/field"
import { Switch } from "@/components/ui/switch"
import { datSuaDoi } from "@/lib/actions/sua-doi"

export function AmendmentSwitch({ checked, ngayMoi }: { checked: boolean; ngayMoi: string }) {
  const [pending, start] = React.useTransition()
  const [on, setOn] = React.useState(checked)
  React.useEffect(() => setOn(checked), [checked])

  return (
    <Field orientation="horizontal" className="w-auto shrink-0 gap-2">
      <Switch
        id="sua-doi"
        checked={on}
        disabled={pending}
        onCheckedChange={(v) => {
          setOn(v)
          start(async () => {
            await datSuaDoi(v)
            toast(v ? "Đã áp dụng văn bản sửa đổi số 1" : "Đã bỏ văn bản sửa đổi", {
              description: v ? `Hạn và yêu cầu tính lại theo ngày đóng thầu ${ngayMoi}.` : "Quay về hồ sơ mời thầu ban đầu.",
            })
          })
        }}
      />
      <FieldLabel htmlFor="sua-doi" className="whitespace-nowrap">
        <span className="hidden xl:inline">Áp dụng văn bản sửa đổi số 1</span>
        <span className="hidden lg:inline xl:hidden">Sửa đổi số 1</span>
        <span className="sr-only lg:hidden">Áp dụng văn bản sửa đổi số 1</span>
      </FieldLabel>
    </Field>
  )
}
