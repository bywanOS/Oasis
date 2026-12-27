# Kontribusi ke Oasis / Contributing to Oasis

[English](#english)

## Bahasa Indonesia

Terima kasih atas minat untuk berkontribusi pada Oasis. Proyek ini
dikembangkan dengan standar sederhana: **klaim harus disertai bukti**.
Standar tersebut berlaku juga untuk kontribusi.

### Sebelum mulai

- Untuk perubahan besar, buka issue terlebih dahulu dan jelaskan masalah
  serta usulan Anda, agar tidak terjadi pengerjaan ganda.
- Stack proyek ini: Rust + Win32/Direct2D (Windows) dan Android.
- Jangan menyertakan kredensial, token, atau data pribadi apa pun di
  commit, issue, maupun pull request.

### Mengirim perubahan

1. Fork repositori ini dan buat branch dari `main`.
2. Buat perubahan sekecil mungkin yang menyelesaikan satu masalah.
3. Perintah verifikasi utama:

```bash
cargo test
```
4. Sertakan bukti di pull request: tangkapan layar untuk perubahan
   tampilan, log untuk perubahan perilaku, dan sebutkan dengan jujur
   bagian yang belum diuji.
5. Tulis commit message yang menjelaskan *apa* yang berubah dan *kenapa*.

### Standar proyek

- Jangan mengarang hasil tes, nomor versi, atau tangkapan layar.
- Aset visual harus berasal dari library/aset asli dengan lisensi yang
  jelas, bukan gambar tangan asal-asalan.
- Apabila belum teruji, nyatakan belum teruji. Keterangan tersebut jauh
  lebih membantu daripada klaim selesai tanpa bukti.

---

## English

Thank you for your interest in contributing to Oasis. The project is
built to a simple standard: **claims need receipts**. That standard
applies to contributions too.

### Before you start

- For larger changes, open an issue first describing the problem and
  your proposal, so work is not duplicated.
- Project stack: Rust + Win32/Direct2D (Windows) and Android.
- Never include credentials, tokens, or personal data in commits,
  issues, or pull requests.

### Sending a change

1. Fork this repository and branch from `main`.
2. Make the smallest change that solves one problem.
3. Main verification command:

```bash
cargo test
```
4. Include evidence in the pull request: screenshots for visual changes,
   logs for behavior changes, and state honestly what has not been tested.
5. Write commit messages that explain *what* changed and *why*.

### Project standard

- Do not fabricate test results, version numbers, or screenshots.
- Visual assets must come from real libraries/assets with a clear
  license, not hand-drawn placeholders.
- If something is untested, state that it is untested. That helps far
  more than an unproven claim of completion.
