# المساهمة في زيتونة

يمكنك فتح تذكرة بالعربية أو الإنجليزية. اذكر إصدار Windows وخطوات تكرار المشكلة والنتيجة المتوقعة وما حدث فعلاً. احذف أسماء المستخدمين والأرقام التسلسلية ومسارات الملفات من الصور والتقارير. احتفظ بسجلات الطاقة على جهازك.

## Working on the code

1. Fork the repository and create a branch from `main`.
2. Keep changes small. Put user-visible strings in both language files and check Arabic reading order, including numbers and units.
3. Keep hardware logic independent of the UI. Use documented interfaces. Any future setting change needs informed consent and a durable journal entry with the original value before the write.
4. Check dependency licenses with `cargo deny` before adding them. The allowed families are MIT, Apache-2.0, BSD, ISC and MPL-2.0.
5. Update the changelog. In your pull request, list tests run, Windows versions tested and any limitations. Redact usernames, serial numbers and private paths. Keep device logs and restore files local.

Never test experimental power changes on a primary laptop. Do not include vendor binaries or drivers.
