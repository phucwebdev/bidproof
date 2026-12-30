"use client"

import * as React from "react"
import type { Locale } from "@/lib/ngon-ngu"

// Compatibility translations for legacy screens that still render Vietnamese
// literals. New UI should use the typed dictionary in `lib/ngon-ngu` directly.
const PAIRS: Record<string, string> = {
  "Chỗ đổi": "Item", "Trước": "Before", "Sau": "After", "Thử": "Test", "Thư viện": "Library",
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
  "Bản dự phòng": "Backup document", "Bản gốc": "Original", "Bản thật": "Issued original", "Bản tự soạn": "Self-prepared",
  "Cần đi xin": "Request from issuer", "Bị trả lại": "Returned", "Chưa có tệp": "No file", "Sẵn sàng": "Ready",
  "Dùng khi": "Use when", "Thay cho": "Replaces", "Hết hạn": "Expires", "Người lo": "Owner", "Cần sửa gì": "What needs fixing",
  "Duyệt": "Approve", "Xem": "View", "Trả lại": "Return", "Xóa hẳn": "Delete permanently", "Thay tệp": "Replace file", "Tải tệp lên": "Upload file",
  "Cất vào thư viện": "Save to library", "Thêm bản dự phòng": "Add backup document", "Tệp PDF hoặc DOCX, nếu đã có": "PDF or DOCX file, if available",
  "Ngày hết hạn, nếu có": "Expiry date, if available", "Cần xong trước": "Due before", "Tôi tự lo": "I will handle it", "Tất cả": "All",
  "Bản hồ sơ mời thầu": "Tender document version", "Sửa đổi số 1": "Amendment 1", "Khôi phục về bản gốc": "Restore original",
  "Nội dung yêu cầu": "Requirement text", "Giấy tờ cần có": "Required document", "Giấy tờ phải còn hạn khi đóng thầu": "Document must be valid at tender close",
  "Giấy tờ, người đọc xác nhận": "Document, reviewer confirmation", "Hạn": "Deadline", "Hạn nộp": "Submission deadline", "Nghi vấn": "Concern",
  "Nghi vấn còn lại": "Remaining concerns", "Chưa soi": "Not reviewed", "Không còn": "None remaining", "Kiểm số": "Verify number",
  "Sửa số": "Edit number", "Đã kiểm": "Verified", "Chưa kiểm": "Not verified", "Kiểm số trên thư": "Verify number on letter",
  "Kiểm hạn giấy tờ": "Verify document expiry", "Không thời hạn": "No expiry", "Hỏi": "Ask", "Câu hỏi": "Questions", "Câu hỏi chung": "General questions",
  "Trạng thái câu hỏi": "Question status", "Chưa hỏi": "Not asked", "Đã hỏi": "Asked", "Đã rõ": "Clear", "Cần hỏi": "Need to ask",
  "Mỗi người chỉ tính cho một vai trò; chứng chỉ phải còn hạn đến ngày đóng thầu.": "Each person counts for one role; certificates must be valid through tender close.",
  "Nhân sự chủ chốt": "Key personnel", "Chứng chỉ": "Certificate", "Chứng nhận": "Certification", "Bằng cấp, chứng nhận và thư bảo lãnh phải là bản thật do nơi cấp phát hành. Văn bản tự soạn phải có người duyệt trước khi dùng.": "Degrees, certificates and guarantees must be originals issued by the issuer. Self-prepared documents require approval before use.",
  "Tên gói": "Tender name", "Mã gói": "Tender code", "Ngày đóng thầu": "Tender close date", "Ngày đăng": "Posted date", "Ngày phát hành hồ sơ mời thầu": "Tender document issue date",
  "Bên thụ hưởng": "Beneficiary", "Người ký có ủy quyền": "Authorized signatory", "Số tiền": "Amount", "Số tiền bằng chữ": "Amount in words", "Ngày hiệu lực": "Effective date", "Ngày ký": "Signing date",
  "Trong thư": "In the letter", "Phải là": "Should be", "Mục": "Item", "Thư bảo lãnh": "Guarantee letter", "Thư bảo lãnh dự thầu": "Bid guarantee letter", "Bảo lãnh dự thầu (đồng)": "Bid guarantee (VND)",
  "Nhập thư bảo lãnh": "Enter guarantee letter", "Cách kiểm": "Verification method", "Cách xem": "View method", "Xem trang gốc": "View original page",
  "Tải lên tệp PDF hoặc DOCX (tối đa 20 MB), xem chữ từng trang và lập bảng nháp bằng AI.": "Upload a PDF or DOCX (up to 20 MB), inspect each page and draft a table with AI.",
  "Tối đa 20 MB. Trang không có chữ sẽ đánh dấu là bản quét.": "Up to 20 MB. Pages without text are marked as scanned.", "Đang tải danh sách tệp...": "Loading file list...", "Trang bản quét:": "Scanned pages:", "trang khác": "more pages",
  "Lập bảng nháp yêu cầu từ tệp": "Draft requirements from file", "Lập bảng nháp": "Draft table", "Nội dung trang": "Page content", "Đang đọc trang": "Reading page", "Không có dữ liệu cho trang": "No data for page",
  "Đã sửa tay": "Edited manually", "Giấy tờ:": "Document:", "Dòng nháp": "Draft row", "Duyệt kết quả AI": "Review AI result", "Nhận đề xuất": "Accept suggestion",
  "Bên trái là danh sách dòng nháp, bên phải là trang gốc có tô nổi câu được trích.": "Draft rows are on the left; the original page with the cited sentence highlighted is on the right.",
  "Câu gốc tìm thấy và được tô nổi ngay trong trang.": "The original sentence was found and highlighted on the page.", "Bản gốc vẫn được giữ nguyên và đã ghi nhật ký.": "The original is preserved and the change was logged.",
  "Thông báo sửa đổi": "Amendment notice", "Dán thông báo sửa đổi tại đây...": "Paste the amendment notice here...", "Làm rõ hồ sơ mời thầu": "Clarify tender document",
  "Thử cho chắc": "Test to be sure", "Thử theo quy tắc, không đoán khả năng xảy ra. Không lưu gì vào gói thầu.": "Test the rules without guessing likelihood. Nothing is saved to the tender.",
  "Lùi ngày đóng thầu": "Postpone tender close", "Tăng số tiền bảo lãnh": "Increase guarantee amount", "Tăng số ngày bảo lãnh": "Increase guarantee days", "Thêm yêu cầu nhân sự": "Add personnel requirement", "Bản đang dùng bị lỗi": "Current version has an error",
  "Hiện vẫn đạt, nhưng hỏng nếu bên mời thầu lùi ngày đóng thầu, tăng bảo lãnh hoặc thêm người.": "It passes now, but fails if the procuring entity postpones tender close, increases the guarantee or adds personnel.",
  "Quyết định dự thầu": "Bid decision", "Chuẩn bị hồ sơ": "Prepare bid", "Rà soát chéo": "Cross-review", "Giám đốc duyệt": "Director approval", "Ký số và nộp": "Digitally sign and submit", "Chờ kết quả": "Awaiting result", "Trúng thầu": "Won", "Không trúng": "Not won", "Không dự thầu": "No bid",
  "Các bước của gói thầu": "Tender steps", "Nhật ký": "Activity log", "Chưa có gì.": "Nothing yet.", "Bạn không xem được nhật ký.": "You cannot view the activity log.", "Bạn không xem được trang này": "You cannot view this page", "Về trang của tôi": "Back to my page",
  "Giao đi": "Assign", "Thêm người": "Add person", "Thêm người vào gói": "Add person to tender", "Việc của ai": "Whose task", "Theo hạn": "By deadline", "Theo trạng thái": "By status", "Theo kết luận": "By conclusion", "Theo nhóm": "By group", "Theo phòng": "By department", "Theo tỉnh": "By province",
  "Danh sách": "List", "Trạng thái": "Status", "Thao tác": "Actions", "Nhóm": "Group", "Phòng lo": "Owner department", "Phòng, bộ phận": "Department", "Vai trò": "Role", "Họ tên": "Full name", "Số định danh": "ID number",
  "Tạo gói": "Create tender", "Tạo gói thầu": "Create tender", "Xuất CSV": "Export CSV", "Tệp CSV trống": "CSV file is empty", "Nhập lại mật khẩu mới": "Confirm new password", "Mật khẩu mới (từ 10 ký tự)": "New password (at least 10 characters)", "Mật khẩu mới (để trống thì giữ nguyên)": "New password (leave blank to keep current)", "Mật khẩu đang dùng": "Current password",
  "Không đủ quyền": "Insufficient permission", "Dữ liệu gửi lên không hợp lệ": "The submitted data is invalid", "Mất kết nối giữa chừng": "Connection lost", "Tệp lớn hơn 20 MB": "File is larger than 20 MB", "Chỉ nhận tệp PDF hoặc DOCX": "Only PDF or DOCX files are accepted",
  "Máy đang đọc chữ từng trang.": "The system is reading each page.", "Chưa bật mô hình AI trên máy chủ (đặt BIDPROOF_AI=gemini và GEMINI_API_KEY).": "AI is not enabled on the server (set BIDPROOF_AI=gemini and GEMINI_API_KEY).", "Agent chưa chạy được": "The agent could not run",
  "Chi phí của mình": "Our cost", "Giá máy quét": "Scanner price", "Giá nhà thầu": "Bidder price", "Giá gói (đồng)": "Tender value (VND)", "Số nhà thầu": "Number of bidders", "Giảm khi trúng": "Discount when won", "Giảm theo số nhà thầu": "Discount by bidder count", "Khoảng giảm": "Discount range", "Mức giảm so với giá gói": "Discount from tender value",
  "Bên trúng": "Winner", "Cùng bên": "Same entity", "Cùng bên mời thầu": "Same procuring entity", "Cùng loại việc": "Same work type", "Cùng tỉnh": "Same province", "Gói lớn nhất": "Largest tender", "Trúng gần nhất": "Most recent win", "Nhà thầu từng trúng": "Past winning bidder", "Từng trúng": "Won before",
  "Tin thầu mới nhất": "Latest tender news", "Báo chí": "Press", "Báo giá": "Quotation", "Mã trên mạng đấu thầu": "National bidding code", "Nguồn công khai": "Public source", "14 ngày qua": "Last 14 days", "Số tin": "News count", "Tổng tin": "Total news", "Mới": "New", "Trực tiếp": "Live", "Đang kết nối": "Connecting", "Đang kết nối lại": "Reconnecting",
  "Công nghệ thông tin": "Information technology", "Giao thông": "Transport", "Giáo dục": "Education", "Y tế": "Healthcare", "Hàng hóa khác": "Other goods", "Hạ tầng đô thị": "Urban infrastructure", "Xây dựng khác": "Other construction", "Tư vấn và dịch vụ": "Consulting and services", "Thủy lợi và môi trường": "Water resources and environment", "Số hóa và lưu trữ": "Digitization and archiving",
  "Thử trước": "Test first", "Tình huống": "Scenario", "Tình trạng": "Condition", "Làm được": "Can do", "Phải hỏi": "Must ask", "Cần bù": "Needs coverage", "Còn lại": "Remaining", "Còn nghi vấn": "Still in question", "Còn ô chưa chọn": "Unselected fields remain",
  "Hạng mục": "Line item", "Hạng mục thuê và đơn giá đã gồm thuế": "Rented item and unit price including tax", "Hạng mục đối tác làm": "Partner work item", "Phương án": "Plan", "Phương án thay": "Replacement plan", "Đối tác": "Partner", "Thanh toán": "Payment", "Tạm ứng": "Advance", "Hỏi thanh toán": "Ask about payment", "Giải quyết kiến nghị": "Handle clarification", "Khảo sát hiện trường": "Site survey",
  "Lấy từ đâu": "Source", "Vì sao": "Why", "Chỗ bị ảnh hưởng": "Affected area", "Nên chuẩn bị sẵn": "Prepare in advance", "Nặng thêm khi": "Worsens when", "Hỏng khi": "Breaks when", "Lùi thêm được": "Can be postponed by", "Phần trăm dự phòng": "Contingency percentage", "Mức giữa": "Middle range", "Mức": "Level",
  "Báo giá đến": "Quotation to", "Báo giá đến ngày": "Quotation through", "Chứng chỉ đến": "Certificate through", "Thời hạn": "Validity", "Thời gian": "Time", "Số ngày bảo lãnh": "Guarantee days", "Số tiền bảo lãnh": "Guarantee amount", "Tên bên thụ hưởng": "Beneficiary name", "Thiếu họ tên": "Full name missing", "Chưa có chứng chỉ": "No certificate", "Chưa có số": "No number",
  "Không gom": "Do not group", "Mọi mốc": "All milestones", "Trước đóng thầu": "Before tender close", "30 ngày tới": "Next 30 days", "90 ngày tới": "Next 90 days",
  "Tổng số": "Total", "Đang hiện": "Showing", "Không có": "None", "Không nêu": "Not specified", "Không nêu công suất": "Capacity not specified", "Không theo ngày": "Not date-based", "Chưa chọn": "Not selected", "Chưa chọn ngày": "No date selected", "Chưa có": "None", "Chưa rõ thuế": "Tax unclear", "Chưa xếp": "Not assigned", "Chưa xếp lĩnh vực": "Industry not assigned",
  "Chưa gửi được tệp": "File could not be sent", "Chưa gửi đọc lại được": "Could not request a re-read", "Chưa lập được": "Could not create", "Chưa lập được bảng nháp bằng AI": "Could not create AI draft", "Chưa nhận nhanh được": "Could not accept quickly", "Chưa nhận được dòng này": "Could not accept this row", "Chưa nhập được danh sách": "Could not import the list", "Chưa nộp": "Not submitted", "Chưa thay được": "Could not replace", "Chưa thêm được nhân sự": "Could not add person", "Chưa thử được": "Could not test", "Chưa tính được": "Could not calculate", "Chưa tải lên được hồ sơ mời thầu": "Could not upload tender document", "Chưa xác nhận được": "Could not confirm", "Chưa xóa được": "Could not delete", "Chưa duyệt được": "Could not approve", "Chưa bỏ được dòng này": "Could not discard this row", "Chưa lưu được": "Could not save", "Chưa lưu được chỉnh sửa": "Could not save edits", "Chưa lưu được giấy tờ": "Could not save document", "Chưa lưu được trạng thái": "Could not save status", "Chưa lưu được văn bản sửa đổi": "Could not save amendment", "Chưa xử lý được đề xuất": "Could not process suggestion",
  "Tỉnh": "Province", "Trụ sở": "Head office", "Nguồn vốn": "Funding source", "Hình thức": "Method", "Loại": "Type", "Loại giá": "Price type", "Lĩnh vực": "Industry", "Thiết bị": "Equipment", "Phần mềm": "Software", "Xây lắp": "Construction", "Tư vấn": "Consulting", "Khác": "Other",
  "Tra cứu": "Lookup", "Đối thủ": "Competitors", "Gói tương tự": "Similar tenders", "Đối tác và dự trù": "Partners and budget", "Đọc hồ sơ mời thầu": "Read tender document",
  "Agent rà thông báo": "Notice review agent", "Chạy agent": "Run agent", "Agent chỉ đề xuất. Người dùng phải kiểm tra và nhận từng việc.": "The agent only suggests. A user must review and accept each task.",
  "Chỉ định thầu": "Direct appointment", "Đấu giá": "Auction", "Điện và năng lượng": "Power and energy", "Đấu giá đất, nhà": "Land and property auction", "Đấu giá tài sản khác": "Other asset auction", "Đấu giá tài sản": "Asset auction", "Chưa rõ lĩnh vực": "Industry unclear",
  "Hai lần nhập mật khẩu mới chưa giống nhau": "The two new passwords do not match", "Đơn giá phải là số nguyên": "The unit price must be an integer", "Phần đối tác nhận phải là số nguyên": "The partner share must be an integer",
  "Đã áp dụng văn bản sửa đổi số 1": "Amendment 1 applied", "Đã bỏ văn bản sửa đổi": "Amendment removed", "Quay về hồ sơ mời thầu ban đầu.": "Returned to the original tender document.", "Đổi mật khẩu": "Change password", "Đã đổi mật khẩu": "Password changed",
  "Tìm trang, yêu cầu, nhân sự hoặc giấy tờ": "Search pages, requirements, people or documents", "Mở nguồn trong thẻ mới": "Open source in a new tab", "Đang gửi": "Sending", "Xóa tìm kiếm": "Clear search",
  "Hôm nay": "Today", "vừa xong": "just now", "hôm nay": "today", "hôm qua": "yesterday", "Không tải được tin thầu": "Could not load tender news", "Tìm tin thầu": "Search tender news", "Đang tải": "Loading", "thông tin tách tự động": "automatically extracted information", "Số tin theo tỉnh": "News by province", "nguồn báo lỗi": "source reported an error",
  "Số tiền (đồng)": "Amount (VND)", "Đủ cam kết theo mẫu": "Meets the template commitment", "Phải nộp gấp 3 vì vi phạm trước đó": "Must submit triple due to a prior violation", "Không đọc được thì để trống.": "Leave blank if unreadable.", "Chưa giao": "Unassigned", "Đã ghi văn bản sửa đổi": "Amendment recorded", "Đã quay về bản gốc": "Restored original", "Đã cập nhật thông tin gói thầu": "Tender information updated", "Đã từng xảy ra": "Has happened before", "Nhập một số nguyên": "Enter an integer", "Thử mục khác": "Try another scenario", "Giá trị mới": "New value", "Đã nhận đề xuất. Việc vẫn chờ giao thủ công.": "Suggestion accepted. The task still awaits manual assignment.", "Đã bỏ đề xuất": "Suggestion discarded", "Đang rà...": "Reviewing...",
  "Đối tác phù hợp": "Suitable partners", "Đồng/trang": "VND/page", "Gói đang làm": "Active tender", "Đối tác nhận": "Partner share", "Đối tác nhận bao nhiêu phần trăm hợp đồng": "What percentage of the contract does the partner receive?",
  "Lịch": "Calendar", "Thị trường": "Market", "Các màn hình chính": "Main screens", "Xếp vào": "Assign to", "người": "people", "Dự phòng": "Backup", "Bảng dự trù": "Budget table", "Đúng tên trong kho": "Exact name in library", "Tư cách, Tài chính, Kỹ thuật": "Eligibility, Financial, Technical", "Xong trước đóng thầu (ngày)": "Complete before tender close (date)", "Đang ghi": "Saving",
  "Đơn giá mỗi trang": "Unit price per page", "Gói trước": "Previous tender", "Giảm": "Discount", "Tính": "Calculate", "Còn": "Remaining", "Nộp hồ sơ": "Submit bid", "mốc": "milestones", "Tên, mã, bên mời thầu": "Name, code, procuring entity", "Đã đóng": "Closed", "Từng trúng ở bên này": "Won at this entity", "Cùng việc": "Same work", "Gói đã trúng": "Won tenders", "Đã bỏ dấu": "Unmarked",
  "Nhập tay, chưa xác nhận": "Entered manually, unconfirmed", "Đã thêm vào kho": "Added to library", "Của ai": "Whose", "Ghi chú": "Notes", "Hết hạn trước ngày đóng thầu": "Expires before tender close", "Đã xem và xác nhận": "Viewed and confirmed", "Chờ tôi": "Waiting for me", "Của tôi": "Mine", "Nộp": "Submit", "Xử lý": "Process", "Đang trượt": "Currently failing", "Đổi là hỏng": "Changing it breaks the check", "Tệp": "File", "Nộp bản khác": "Submit another version", "Nộp tệp": "Submit file", "Đủ cam kết": "Commitment met", "Có ủy quyền": "Authorized", "Số máy đọc được": "Readable number", "So từng ô với bản gốc. Không đọc được thì để trống.": "Compare each field with the original. Leave blank if unreadable.", "Đã thay, máy đang soi lại": "Replaced; the system is reviewing again",
  "Liên hệ": "Contact", "Liên hệ để làm gì": "What is this contact for?", "Điện thoại cơ quan": "Office phone", "Địa chỉ": "Address", "Giấy có hạn": "Time-limited document", "Đã chép câu hỏi": "Question copied", "Không chép được": "Could not copy", "Tìm chỗ bị khoanh": "Find highlighted issue", "Đấu thầu": "Procurement", "Kế toán": "Accounting", "Kỹ thuật": "Technical", "Hành chính": "Administration", "Nhóm hồ sơ": "Document group", "Mở bảo lãnh": "Open guarantee", "Mở nhân sự": "Open people",
  "Đã đọc": "Read", "Tệp vượt quá 20 MB": "File exceeds 20 MB", "Đã tải lên hồ sơ mời thầu": "Tender document uploaded", "Đã đưa tệp vào hàng chờ đọc lại": "File queued for re-reading", "Đang trích...": "Extracting...", "Chưa có dòng nháp nào trong mục này. Tải hồ sơ mời thầu ở trang Yêu cầu rồi bấm “Lập bảng nháp”.": "No draft rows in this section. Upload a tender document on Requirements, then click “Draft table”.",
  "Đã thêm bản, chưa gửi được tệp": "Backup added, but the file could not be sent", "Thay cho giấy tờ": "Replaces document", "bản dự phòng": "backup document", "chưa có": "not available", "chưa rõ": "unclear", "chỗ": "issues", "chưa đọc được số tiền": "amount could not be read",
  "Bấm số trang để mở đúng trang trong hồ sơ mời thầu gốc.": "Click a page number to open that page in the original tender document.", "Gửi đề nghị làm rõ ít nhất 3 ngày làm việc trước ngày đóng thầu. Chưa trừ ngày nghỉ lễ.": "Send clarification requests at least 3 working days before tender close. Public holidays are not excluded.",
  "Dự trù": "Budget", "Còn lại theo mức giá": "Remaining by price", "Gói cùng loại việc, cùng hình thức, giá từ một nửa đến gấp đôi. Ít hơn 10 gói thì nới dần. Chỉ định thầu không trộn với đấu thầu có cạnh tranh.": "Tenders with the same work type and method, priced from half to double. The range expands below 10 tenders. Direct appointments are not mixed with competitive bids.", "Gói đem tính": "Tender being calculated", "Giảm mức giữa": "Middle discount", "Tám trong mười gói nằm trong khoảng này. Dưới 5 gói thì không nói khoảng.": "Eight out of ten tenders fall in this range. Do not show a range below five tenders.", "Dữ liệu đến": "Data through", "Đầu mối": "Contact point", "Gói đã mời": "Invited tenders", "Mọi lĩnh vực có trong dữ liệu.": "All industries present in the data.", "Tổng giá trúng": "Total winning value", "Đã hủy": "Cancelled",
}
const REVERSE = Object.fromEntries(Object.entries(PAIRS).map(([vi, en]) => [en, vi])) as Record<string, string>

function translateText(value: string, locale: Locale) {
  const trimmed = value.trim()
  const exact = (locale === "en" ? PAIRS : REVERSE)[trimmed]
  if (exact) return value.replace(trimmed, exact)
  const day = trimmed.match(/^(\d+) ngày$/)
  if (day) return value.replace(trimmed, `${day[1]} ${locale === "en" ? "days" : "ngày"}`)
  const lam = locale === "en" ? trimmed.match(/^Làm hết: đỡ (\d+)\/(\d+)$/) : trimmed.match(/^All done: covers (\d+)\/(\d+)$/)
  if (lam) return value.replace(trimmed, `${locale === "en" ? "All done: covers" : "Làm hết: đỡ"} ${lam[1]}/${lam[2]}`)
  const page = trimmed.match(/^Trang (\d+)$/)
  if (page) return value.replace(trimmed, `${locale === "en" ? "Page" : "Trang"} ${page[1]}`)
  const remaining = locale === "en" ? trimmed.match(/^còn (\d+) ngày$/) : trimmed.match(/^in (\d+) days$/)
  if (remaining) return value.replace(trimmed, `${locale === "en" ? "in" : "còn"} ${remaining[1]} ${locale === "en" ? "days" : "ngày"}`)
  const step = locale === "en" ? trimmed.match(/^Bước (\d+)$/) : trimmed.match(/^Step (\d+)$/)
  if (step) return value.replace(trimmed, `${locale === "en" ? "Step" : "Bước"} ${step[1]}`)
  const pageTitle = locale === "en" ? trimmed.match(/^Trang gốc (\d+)$/) : trimmed.match(/^Original page (\d+)$/)
  if (pageTitle) return value.replace(trimmed, `${locale === "en" ? "Original page" : "Trang gốc"} ${pageTitle[1]}`)
  const accepted = locale === "en" ? trimmed.match(/^Đã nhận (.+)$/) : trimmed.match(/^Accepted (.+)$/)
  if (accepted) return value.replace(trimmed, `${locale === "en" ? "Accepted" : "Đã nhận"} ${accepted[1]}`)
  const document = locale === "en" ? trimmed.match(/^Giấy tờ: (.+)$/) : trimmed.match(/^Document: (.+)$/)
  if (document) return value.replace(trimmed, `${locale === "en" ? "Document" : "Giấy tờ"}: ${document[1]}`)
  const replace = locale === "en" ? trimmed.match(/^Thay cho (.+)$/) : trimmed.match(/^Replaces (.+)$/)
  if (replace) return value.replace(trimmed, `${locale === "en" ? "Replaces" : "Thay cho"} ${replace[1]}`)
  const selectedPage = locale === "en" ? trimmed.match(/^Chọn dòng trang (\d+)$/) : trimmed.match(/^Select row on page (\d+)$/)
  if (selectedPage) return value.replace(trimmed, `${locale === "en" ? "Select row on page" : "Chọn dòng trang"} ${selectedPage[1]}`)
  const pageData = locale === "en" ? trimmed.match(/^Không có dữ liệu cho trang (\d+)\.$/) : trimmed.match(/^No data for page (\d+)\.$/)
  if (pageData) return value.replace(trimmed, `${locale === "en" ? "No data for page" : "Không có dữ liệu cho trang"} ${pageData[1]}.`)
  const readingPage = locale === "en" ? trimmed.match(/^Đang đọc trang (\d+)\.\.\.$/) : trimmed.match(/^Reading page (\d+)\.\.\.$/)
  if (readingPage) return value.replace(trimmed, `${locale === "en" ? "Reading page" : "Đang đọc trang"} ${readingPage[1]}...`)
  const bulletDays = locale === "en" ? trimmed.match(/^· (\d+) ngày$/) : trimmed.match(/^· (\d+) days$/)
  if (bulletDays) return value.replace(trimmed, `· ${bulletDays[1]} ${locale === "en" ? "days" : "ngày"}`)
  if (locale === "en" && trimmed === "· đã đóng") return value.replace(trimmed, "· closed")
  if (locale === "vi" && trimmed === "· closed") return value.replace(trimmed, "· đã đóng")
  const extracted = locale === "en" ? trimmed.match(/^Đã trích (\d+) dòng/) : trimmed.match(/^Extracted (\d+) rows/)
  if (extracted) return value.replace(locale === "en" ? /^Đã trích/ : /^Extracted/, locale === "en" ? "Extracted" : "Đã trích").replace(locale === "en" ? / dòng/ : / rows/, locale === "en" ? " rows" : " dòng")
  const showing = locale === "en" ? trimmed.match(/^Đang hiện (\d+) trên (\d+)$/) : trimmed.match(/^Showing (\d+) of (\d+)$/)
  if (showing) return value.replace(trimmed, `${locale === "en" ? "Showing" : "Đang hiện"} ${showing[1]} ${locale === "en" ? "of" : "trên"} ${showing[2]}`)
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
