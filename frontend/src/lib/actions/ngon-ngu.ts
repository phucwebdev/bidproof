"use server"

import { cookies } from "next/headers"
import { LOCALE_COOKIE, localeFrom } from "@/lib/ngon-ngu"

export async function doiNgonNgu(value: string) {
  const locale = localeFrom(value)
  ;(await cookies()).set(LOCALE_COOKIE, locale, { httpOnly: false, sameSite: "lax", path: "/", maxAge: 60 * 60 * 24 * 365 })
}
