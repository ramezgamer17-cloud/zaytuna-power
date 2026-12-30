# زيتونة | Zaytuna Power

مشروع مجاني ومفتوح المصدر لمساعدة مستخدمي اللابتوب في غزة على إطالة وقت البطارية وفهم تكلفة الكهرباء. نستهدف Windows 10 وWindows 11 بمعمارية 64 بت، بواجهة عربية وإنجليزية.

**حالة المشروع** — نختبر عرض العربية واتجاه النص. لا توجد نسخة جاهزة لتوفير الطاقة بعد، ولا تغيّر هذه المرحلة إعدادات جهازك.

نبدأ بقياس استهلاك البطارية الذي يبلّغ عنه الجهاز. إذا لم يوفّر الجهاز قراءة للطاقة الداخلة من الشاحن، سنوضّح ذلك. سنختبر أي تحسّن تحت حمل مماثل على الجهاز نفسه.

نرحّب بالمساهمة عبر [فتح تذكرة](https://github.com/ramezgamer17-cloud/zaytuna-power/issues) أو إرسال طلب دمج. راجع [دليل المساهمة](CONTRIBUTING.md) قبل مشاركة نتائج الاختبارات.

## English

Zaytuna Power is a free, open-source project for laptop users in Gaza and anyone with limited access to electricity. Our goal is to extend battery runtime and show the cost of laptop use on 64-bit Windows 10 and 11.

**Current milestone** — Validate Arabic text and right-to-left layout. No power controls are available yet.

### Roadmap

- Start with a read-only hardware report, power measurements and local CSV export.
- Add reversible CPU and display controls, then supported GPU controls.
- Introduce automatic profiles, a tray menu and optional background activity suggestions.
- Compare discharge rates under matched workloads and report unavailable readings explicitly.

Power controls will require consent and a local restore journal. Charging automation remains undecided until measurements are available. The project is free to use. No account or donation is required.

[Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md) · [MIT license](LICENSE)

### Run the interface preview

To try the preview without a local compiler, sign in to GitHub, open the latest successful [Windows checks on main](https://github.com/ramezgamer17-cloud/zaytuna-power/actions/workflows/windows.yml?query=branch%3Amain+event%3Apush), and download `zaytuna-windows-x64-preview` under Artifacts. Extract the ZIP. The executable is an unsigned development build. Compare its SHA-256 with the hash in the build log before opening it.

To compile the Rust source locally using the MSVC target on Windows x64, install stable Rust, Visual Studio C++ Build Tools and a Windows SDK. Run the following from the project root.

```powershell
cargo run --locked -p zaytuna-power
```

The preview uses native controls and the installed Segoe UI font. It starts in Arabic. Switch to English and back, or press Escape to close. The displayed 72% is a fixed example. This preview has no hardware access, background service or administrator prompt.

### Checks

```powershell
cargo deny check licenses
cargo about generate --workspace --locked --format json -o target-licenses.json
cargo build --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo fmt --all -- --check
```
