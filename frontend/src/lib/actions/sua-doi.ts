"use server"

import { cookies } from "next/headers"
import { revalidatePath } from "next/cache"


export async function datSuaDoi(apDung: boolean) {
  const c = await cookies()
  if (apDung) c.set("sua_doi", "1", { path: "/", sameSite: "lax" })
  else c.delete("sua_doi")
  revalidatePath("/", "layout")
}
