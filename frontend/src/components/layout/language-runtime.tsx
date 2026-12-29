"use client"

import * as React from "react"
import type { Locale } from "@/lib/ngon-ngu"

// Compatibility translations for legacy screens that still render Vietnamese
// literals. New UI should use the typed dictionary in `lib/ngon-ngu` directly.
const PAIRS: Record<string, string> = {
  "Hồ sơ": "Tender documents", "Hồ sơ mời thầu": "Tender document", "Soi hồ sơ": "Review",
  "Gói thầu": "Tender", "Yêu cầu": "Requirements", "Nhân sự": "People", "Việc": "Tasks",
  "Thay đổi": "Amendment", "Quy trình": "Process", "Tìm hiểu": "Research", "Tin thầu": "Tender news",
  "Công ty": "Company", "Giấy tờ": "Documents", "Thành viên": "Members", "Thư viện đề phòng": "Spare library",
  "Đăng nhập": "Sign in", "Đăng xuất": "Sign out", "Tên đăng nhập": "Username", "Mật khẩu": "Password",
  "Quên mật khẩu? Hỏi quản trị.": "Forgot your password? Ask an administrator.", "Mở ứng dụng": "Open app",
  "Tìm nhanh": "Quick search", "Tìm": "Search", "Tìm gói": "Search tenders", "Tìm yêu cầu": "Search requirements",
  "Tìm giấy tờ": "Search documents", "Tìm người": "Search people", "Tìm tin": "Search news", "Lưu": "Save",
  "Lưu thay đổi": "Save changes", "Lưu chỉnh sửa": "Save edits", "Lưu nhân sự": "Save person", "Thêm": "Add",
  "Thêm yêu cầu": "Add requirement", "Thêm tài khoản": "Add account", "Thêm liên hệ": "Add contact", "Sửa": "Edit",
  "Xóa": "Delete", "Bỏ": "Discard", "Bỏ chọn": "Clear selection", "Chọn": "Select", "Xác nhận": "Confirm",
  "Hủy": "Cancel", "Quay về bản gốc": "Restore original", "Đã lưu": "Saved", "Đã xóa": "Deleted",
  "Đã duyệt": "Approved", "Đã nhận": "Accepted", "Đã đánh dấu": "Marked", "Chưa có gói thầu": "No tender selected",
  "Đang lưu": "Saving", "Đang tải lên...": "Uploading...", "Tải PDF / DOCX": "Upload PDF / DOCX",
  "Đang đọc": "Reading", "Chờ đọc": "Waiting to read", "Lỗi đọc": "Read error", "Không ghi": "Not recorded",
  "Không": "No", "Có": "Yes", "Chưa rõ": "Unknown", "Đã qua": "Past", "Quá hạn": "Overdue",
  "Đạt": "Pass", "Thiếu": "Missing", "Chưa kiểm được": "Not verified", "Cần người xem": "Needs review",
  "Đang dùng": "Active", "Chưa có mật khẩu": "No password", "Đã khóa": "Locked",
  "Trong 7 ngày": "Within 7 days", "Sau 7 ngày": "After 7 days", "Không đổi": "No change", "Không bắt buộc": "Optional",
  "Trang": "Page", "Cần xem lại": "Needs review", "Đã xác nhận": "Confirmed", "Chờ duyệt": "Pending approval",
  "Chờ nhận": "Pending review", "Mời thầu": "Invitation to tender", "Đóng thầu": "Tender closes",
  "Bên mời thầu": "Procuring entity", "Nhà thầu": "Bidder", "Giá gói": "Tender value", "Nguồn": "Source",
  "Nguyên văn": "Original text", "Kết luận": "Conclusion", "Phụ trách": "Owner", "Phòng": "Department",
  "Không kết nối được máy chủ": "Could not connect to the server", "Kiểm tra kết nối rồi thử lại.": "Check your connection and try again.",
  "Cần xong": "Due", "Dùng cho": "Used for", "Gói này": "This tender", "Mọi gói": "All tenders",
  "Hồ sơ dự thầu,": "Tender documents,", "không sót một chữ.": "without missing a word.",
  "Đối chiếu hồ sơ mời thầu với giấy tờ, nhân sự và bảo lãnh của công ty.": "Compare tender documents with your company's records, people and guarantees.",
  "Xem cách làm": "See how it works", "Một gói thầu sau khi đối chiếu": "One tender after review",
  "yêu cầu": "requirements", "đang thiếu": "missing", "vị trí trống": "open positions", "gói tương tự": "similar tenders",
  "Cách làm": "How it works", "Bước": "Step", "Tách hồ sơ mời thầu": "Split the tender document",
  "Đối chiếu kho giấy tờ": "Check the document library", "Giao việc theo hạn": "Assign by deadline", "Trình giám đốc": "Present to the director",
  "Màn hình": "Screens", "Nguyên tắc": "Principles", "Rà gói thầu tiếp theo": "Review the next tender",
  "Thiếu căn cứ thì ghi “Chưa kiểm được”": "When evidence is missing, write “Not verified”",
  "Ngày, tiền, nhân sự tính bằng quy tắc": "Dates, amounts and people follow rules",
  "Số thị trường luôn kèm nguồn": "Market figures always include a source",
  "Nêu câu hỏi, không kết luận ai sai": "Ask questions instead of declaring blame",
  "Giá trúng": "Winning price", "Giá dự thầu": "Bid price", "Mức thấp hơn giá gói": "Below tender value",
  "Bỏ qua đến nội dung": "Skip to content", "Liên kết cuối trang": "Footer links", "Mục trên trang": "On this page",
  "Mở menu": "Open menu", "Bảo lãnh": "Guarantee", "Đội AI Match, VNPT AI Hackathon 2026": "AI Match team, VNPT AI Hackathon 2026",
}
const REVERSE = Object.fromEntries(Object.entries(PAIRS).map(([vi, en]) => [en, vi])) as Record<string, string>

function translateText(value: string, locale: Locale) {
  const trimmed = value.trim()
  const exact = (locale === "en" ? PAIRS : REVERSE)[trimmed]
  if (exact) return value.replace(trimmed, exact)
  const day = trimmed.match(/^(\d+) ngày$/)
  if (day) return value.replace(trimmed, `${day[1]} ${locale === "en" ? "days" : "ngày"}`)
  const page = trimmed.match(/^Trang (\d+)$/)
  if (page) return value.replace(trimmed, `${locale === "en" ? "Page" : "Trang"} ${page[1]}`)
  const remaining = locale === "en" ? trimmed.match(/^còn (\d+) ngày$/) : trimmed.match(/^in (\d+) days$/)
  if (remaining) return value.replace(trimmed, `${locale === "en" ? "in" : "còn"} ${remaining[1]} ${locale === "en" ? "days" : "ngày"}`)
  const step = locale === "en" ? trimmed.match(/^Bước (\d+)$/) : trimmed.match(/^Step (\d+)$/)
  if (step) return value.replace(trimmed, `${locale === "en" ? "Step" : "Bước"} ${step[1]}`)
  return value
}

function translate(root: HTMLElement, locale: Locale) {
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT)
  const nodes: Text[] = []
  while (walker.nextNode()) {
    const node = walker.currentNode as Text
    if (node.parentElement && !["SCRIPT", "STYLE", "NOSCRIPT"].includes(node.parentElement.tagName)) nodes.push(node)
  }
  for (const node of nodes) {
    const current = node.nodeValue ?? ""
    const next = translateText(current, locale)
    if (next !== current) node.nodeValue = next
  }
  for (const element of root.querySelectorAll<HTMLElement>("[placeholder], [title], [aria-label]")) {
    for (const attr of ["placeholder", "title", "aria-label"] as const) {
      const value = element.getAttribute(attr)
      if (value) {
        const next = translateText(value, locale)
        if (next !== value) element.setAttribute(attr, next)
      }
    }
  }
}

export function LanguageRuntime({ locale, children }: { locale: Locale; children: React.ReactNode }) {
  const root = React.useRef<HTMLDivElement>(null)
  const translating = React.useRef(false)
  React.useEffect(() => {
    const element = root.current
    if (!element) return
    const apply = () => {
      if (translating.current) return
      translating.current = true
      translate(element, locale)
      translating.current = false
    }
    apply()
    const observer = new MutationObserver(apply)
    observer.observe(element, { subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: ["placeholder", "title", "aria-label"] })
    return () => observer.disconnect()
  }, [locale])
  return <div ref={root} className="contents" data-locale={locale}>{children}</div>
}
