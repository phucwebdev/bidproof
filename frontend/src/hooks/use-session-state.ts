"use client"

import * as React from "react"

/** Giữ trạng thái trong sessionStorage của trình duyệt; đóng trình duyệt là mất. */
export function useSessionState<T>(key: string, initial: T) {
  const [value, setValue] = React.useState<T>(initial)

  React.useEffect(() => {
    try {
      const raw = sessionStorage.getItem(key)
      if (raw) setValue(JSON.parse(raw) as T)
    } catch {
      /* trình duyệt chặn lưu */
    }
  }, [key])

  const set = React.useCallback(
    (next: T | ((prev: T) => T)) => {
      setValue((prev) => {
        const v = typeof next === "function" ? (next as (p: T) => T)(prev) : next
        try {
          sessionStorage.setItem(key, JSON.stringify(v))
        } catch {
          /* trình duyệt chặn lưu */
        }
        return v
      })
    },
    [key],
  )

  return [value, set] as const
}
