"use client"

import * as React from "react"

/**
 * Như useTransition, dùng cho nút gọi server action có làm mới trang.
 *
 * React đi kèm Next 15.5 thỉnh thoảng bỏ sót tín hiệu "dữ liệu đã về": máy chủ lưu xong và trả đủ trang mới
 * nhưng màn hình đứng ở trạng thái cũ, nút mờ mãi. Một cập nhật bất kỳ làm React vẽ tiếp phần đang chờ,
 * nên trong lúc chờ cứ nhắc đều. Lên Next 16 thì thử lại, hết lỗi thì bỏ tệp này.
 */
export function useLuu(): [boolean, React.TransitionStartFunction] {
  const [dangGui, startTransition] = React.useTransition()
  const [, nhac] = React.useReducer((n: number) => n + 1, 0)
  React.useEffect(() => {
    if (!dangGui) return
    const hen = setInterval(nhac, 300)
    return () => clearInterval(hen)
  }, [dangGui])
  return [dangGui, startTransition]
}
