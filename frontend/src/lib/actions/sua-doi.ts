"use server"

import { cookies } from "next/headers"
import { revalidatePath } from "next/cache"


export async function datSuaDoi(apDung: boolean) {
  const c = await cookies()
  if (apDung) c.delete("sua_doi")
  else c.set("sua_doi", "0", { path: "/", sameSite: "lax" })
  revalidatePath("/", "layout")
}
