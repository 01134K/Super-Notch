// ---- Backup ------------------------------------------------------------
$("export").addEventListener("click", async () => {
  try {
    if (await invoke("export_config")) toast(t("exported"));
  } catch (e) {
    toast(`${t("exportFailed")}: ${e}`, true);
  }
});
$("import").addEventListener("click", async () => {
  try {
    const c = await invoke("import_config");
    if (c) { config = c; previewPage = 0; render(); toast(t("imported")); }
  } catch (e) {
    toast(`${t("importFailed")}: ${e}`, true);
  }
});
