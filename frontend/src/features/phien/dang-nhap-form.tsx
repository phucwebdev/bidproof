"use client"

import * as React from "react"

import { Button } from "@/components/ui/button"
import { Field, FieldError, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { dangNhap } from "@/lib/actions/phien"

export function DangNhapForm() {
  const [kq, action, dangGui] = React.useActionState(dangNhap, null)
  const [ten, setTen] = React.useState("")
  return (
    <form action={action} className="flex flex-col gap-5">
      <FieldGroup>
        <Field>
          <FieldLabel htmlFor="ten-dang-nhap">Tên đăng nhập</FieldLabel>
          <Input id="ten-dang-nhap" name="ten_dang_nhap" autoComplete="username" autoCapitalize="none" spellCheck={false} required maxLength={40} value={ten} onChange={(e) => setTen(e.target.value)} />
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
