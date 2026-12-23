// Lọc bảng, mở chi tiết, hộp thoại. Trạng thái việc và giấy tờ thêm tay lưu qua API của máy chủ;
// bản demo một tệp không có máy chủ (không có data-api) nên giữ trong phiên trình duyệt.
{
  const api = document.querySelector(".app")?.dataset.api;
  const nho = {
    doc(khoa, mac_dinh) { try { return JSON.parse(sessionStorage.getItem(khoa)) ?? mac_dinh; } catch { return mac_dinh; } },
    ghi(khoa, gia_tri) { try { sessionStorage.setItem(khoa, JSON.stringify(gia_tri)); } catch { /* trình duyệt chặn lưu */ } },
  };
  const viec = api ? {} : nho.doc("viec", {}), them = api ? [] : nho.doc("them", []);

  // Trả về null khi lưu được, không thì câu báo lỗi.
  const gui = async (url, method, body) => {
    try {
      const r = await fetch(url, { method, headers: { "content-type": "application/json" }, body: JSON.stringify(body) });
      if (r.ok) return { loi: null, du_lieu: r.status === 204 ? null : await r.json() };
      return { loi: (await r.json().catch(() => ({}))).loi ?? `Máy chủ trả lỗi ${r.status}` };
    } catch { return { loi: "Không kết nối được máy chủ" }; }
  };

  const loc = (app) => {
    const tu = (app.querySelector("[data-tim]")?.value ?? "").trim().toLowerCase();
    const o = [...app.querySelectorAll("[data-loc]")];
    const bang = app.querySelector(".thanh ~ table");
    if (!bang) return;
    let con = 0;
    for (const tr of bang.tBodies[0].rows) {
      const hien = tr.textContent.toLowerCase().includes(tu) && o.every((s) => !s.value || tr.dataset[s.dataset.loc] === s.value);
      tr.hidden = !hien;
      con += hien;
    }
    app.querySelector(".trong").hidden = con > 0;
    const kl = app.querySelector('[data-loc="kl"]')?.value;
    for (const n of app.querySelectorAll("[data-loc-nhanh]")) n.setAttribute("aria-pressed", String(n.dataset.locNhanh === kl));
  };

  const chon = (tr, cuon) => {
    const app = tr.closest(".app");
    for (const r of tr.parentNode.rows) r.classList.toggle("dang", r === tr);
    const mau = tr.querySelector("template"), than = app.querySelector(".than-tam");
    if (mau && than) than.replaceChildren(mau.content.cloneNode(true));
    for (const m of app.querySelectorAll("[data-cho]")) m.classList.toggle("dang", m.dataset.cho === tr.dataset.muc);
    if (cuon && matchMedia("(max-width: 1080px)").matches) (mau ? than : app.querySelector(".thu")).scrollIntoView({ block: "start" });
  };

  const gan_nhan = (bang) => {
    const ten = [...bang.tHead.rows[0].cells].map((c) => c.textContent);
    for (const tr of bang.tBodies[0].rows) [...tr.cells].forEach((c, i) => (c.dataset.l = ten[i]));
  };

  const them_dong = (kho, g) => {
    const tr = kho.insertRow(-1);
    tr.dataset.loai = g.loai;
    const ngay = g.het_han ? g.het_han.split("-").reverse().join("/") : "Không ghi";
    for (const chu of [g.ten, g.loai, g.cua_ai, ngay, "Nhập tay, chưa xác nhận"]) tr.insertCell().textContent = chu;
    tr.cells[0].style.fontWeight = 600;
    gan_nhan(kho.parentNode);
  };

  const dat_viec = (s, gia_tri) => { s.value = gia_tri; s.closest("tr").dataset.tt = gia_tri; };

  // Dự trù: tính lại khi sửa khối lượng, đơn giá hoặc dự phòng. Ô trống thì không ra tổng.
  const so = (n) => Math.round(n).toLocaleString("vi-VN");
  const tinh = (b) => {
    let goc = 0, du = true;
    for (const tr of b.querySelectorAll("tr[data-hang]")) {
      const [kl, dg] = [...tr.querySelectorAll("input")].map((i) => (i.value === "" || !i.validity.valid ? NaN : i.valueAsNumber));
      const tien = kl * dg;
      tr.querySelector("output").textContent = Number.isNaN(tien) ? "Chưa có" : so(tien);
      if (Number.isNaN(tien)) du = false; else goc += tien;
    }
    const o = b.querySelector("[data-du-phong]"), dp = o.validity.valid ? o.valueAsNumber : NaN;
    const tong = du ? goc * (1 + dp / 100) : NaN, gia = Number(b.dataset.gia);
    const dat = (ten, chu) => (b.querySelector(`[data-ra="${ten}"]`).textContent = chu);
    const thieu = Number.isNaN(tong);
    dat("tong", thieu ? "Chưa đủ số liệu" : so(tong) + " đồng");
    dat("con", thieu ? "Chưa tính được" : so(gia - tong) + " đồng (" + ((100 * (gia - tong)) / gia).toFixed(1).replace(".", ",") + "%)");
    dat("trang", thieu ? "Chưa tính được" : so(tong / Number(b.dataset.trang)) + " đồng");
    b.querySelector('[data-ra="con"]').classList.toggle("chu-thieu", tong > gia);
  };
  document.querySelectorAll(".du-tru").forEach(tinh);
  document.querySelectorAll(".xep").forEach(gan_nhan);
  document.querySelectorAll("[data-viec]").forEach((s) => viec[s.dataset.viec] && dat_viec(s, viec[s.dataset.viec]));
  document.querySelectorAll("tbody.kho").forEach((k) => them.forEach((g) => them_dong(k, g)));
  document.querySelectorAll(".chon").forEach((b) => chon(b.querySelector("tbody tr"), false));

  document.addEventListener("input", (e) => {
    if (e.target.matches("[data-tim], [data-loc]")) loc(e.target.closest(".app"));
    const dt = e.target.closest(".du-tru");
    if (dt) tinh(dt);
  });
  document.addEventListener("change", async (e) => {
    const ma = e.target.dataset?.viec;
    if (!ma) return;
    const cung = document.querySelectorAll(`[data-viec="${CSS.escape(ma)}"]`);
    const truoc = e.target.closest("tr").dataset.tt, moi = e.target.value;
    cung.forEach((s) => dat_viec(s, moi));
    if (!api) { viec[ma] = moi; nho.ghi("viec", viec); return; }
    const { loi } = await gui(`${api}/trang-thai`, "PUT", { khoa: ma, gia_tri: moi });
    if (loi) { cung.forEach((s) => dat_viec(s, truoc)); alert(`Chưa lưu được trạng thái: ${loi}`); }
  });
  document.addEventListener("submit", async (e) => {
    if (!e.target.closest('[data-ten="them"]')) return;
    e.preventDefault();
    const form = e.target, nut = form.querySelector("button:not([type])");
    let g = Object.fromEntries(new FormData(form));
    if (api) {
      nut.disabled = true;
      const { loi, du_lieu } = await gui("/api/giay-to", "POST", { ...g, het_han: g.het_han || null });
      nut.disabled = false;
      if (loi) return alert(`Chưa lưu được giấy tờ: ${loi}`);
      g = du_lieu;
    } else {
      them.push(g);
      nho.ghi("them", them);
    }
    document.querySelectorAll("tbody.kho").forEach((k) => them_dong(k, g));
    form.reset();
    form.closest("dialog").close();
  });
  document.addEventListener("click", (e) => {
    const t = e.target, app = t.closest(".app");
    if (!app) return;
    const ben = app.querySelector(".ben");
    if (t.closest(".mo-ben")) return ben.classList.add("mo");
    if (!t.closest(".ben > *")) ben.classList.remove("mo");
    const mo = t.closest("[data-mo]");
    if (mo) return app.querySelector(`dialog[data-ten="${mo.dataset.mo}"]`).showModal();
    if (t.closest("[data-dong]")) return t.closest("dialog").close();
    const chep = t.closest("[data-chep]");
    if (chep) {
      const bao = (chu) => { chep.textContent = chu; setTimeout(() => (chep.textContent = "Chép câu hỏi"), 1800); };
      try { navigator.clipboard.writeText(chep.dataset.chep).then(() => bao("Đã chép"), () => bao("Không chép được")); } catch { bao("Không chép được"); }
      return;
    }
    const nhanh = t.closest("[data-loc-nhanh]");
    if (nhanh) {
      const s = app.querySelector('[data-loc="kl"]');
      s.value = s.value === nhanh.dataset.locNhanh ? "" : nhanh.dataset.locNhanh;
      return loc(app);
    }
    const tr = t.closest(".chon tbody tr");
    if (tr) chon(tr, true);
  });
  document.addEventListener("keydown", (e) => { if (e.key === "Escape") document.querySelectorAll(".ben.mo").forEach((b) => b.classList.remove("mo")); });
}
