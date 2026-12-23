"use client"

import * as React from "react"

import { Button } from "@/components/ui/button"
import { Field, FieldError, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { dangNhap, dangNhapMau } from "@/lib/actions/phien"
import type { TaiKhoanMau } from "@/lib/types"

export function DangNhapForm() {
  const [kq, action, dangGui] = React.useActionState(dangNhap, null)
  const [email, setEmail] = React.useState("")
  return (
    <form action={action} className="flex flex-col gap-5">
      <FieldGroup>
        <Field>
          <FieldLabel htmlFor="email">Email</FieldLabel>
          <Input id="email" name="email" type="email" autoComplete="username" required value={email} onChange={(e) => setEmail(e.target.value)} />
        </Field>
        <Field>
          <FieldLabel htmlFor="mat-khau">Mật khẩu</FieldLabel>
          <Input id="mat-khau" name="mat_khau" type="password" autoComplete="current-password" required maxLength={200} />
        </Field>
      </FieldGroup>
      {kq?.loi && <FieldError role="alert">{kq.loi}</FieldError>}
      <Button type="submit" disabled={dangGui}>
        {dangGui ? "Đang đăng nhập" : "Đăng nhập"}
      </Button>
    </form>
  )
}

export function ChonTaiKhoanMau({ ds }: { ds: TaiKhoanMau[] }) {
  const [kq, action, dangGui] = React.useActionState(dangNhapMau, null)
  return (
    <div className="flex flex-col gap-3">
      <ul className="divide-y border">
        {ds.map((t) => (
          <li key={t.id}>
            <button
              type="button"
              onClick={() => React.startTransition(() => action(t.id))}
              disabled={dangGui}
              className="flex w-full flex-col gap-0.5 px-4 py-2.5 text-left transition-colors outline-none hover:bg-muted focus-visible:bg-muted focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-60 sm:flex-row sm:items-baseline sm:justify-between sm:gap-4"
            >
              <span className="text-sm font-medium">{t.ten_vai_tro}</span>
              <span className="text-xs text-muted-foreground">
                {t.ho_ten}, {t.phong}
              </span>
            </button>
          </li>
        ))}
      </ul>
      {kq?.loi && <FieldError role="alert">{kq.loi}</FieldError>}
    </div>
  )
}
