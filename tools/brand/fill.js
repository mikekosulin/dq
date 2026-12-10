(() => {
  const q = new URLSearchParams(location.search);
  const lang = q.get("lang") || "en";
  const s = window.STRINGS[lang] || window.STRINGS.en;
  document.documentElement.lang = lang;
  if (q.get("theme") === "light") document.body.classList.add("light");
  for (const k of ["tag", "accent", "sub"]) {
    const el = document.getElementById(k);
    if (el) el.textContent = s[k];
  }
})();
