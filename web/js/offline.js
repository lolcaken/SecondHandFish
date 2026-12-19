// This status refers to the current installation. Home Screen apps on
// iOS may have a separate storage area from the original Safari tab.
(() => {
  const label = document.getElementById("availability");
  const workers = navigator.serviceWorker;
  const report = (ready) => {
    label.textContent = ready ? "Ready offline" : "Online only";
    label.classList.toggle("ready", ready);
  };
  if (!workers) return report(false);

  let checking = false;
  function check() {
    const worker = workers.controller;
    if (!worker || checking) return;
    checking = true;
    const { port1, port2 } = new MessageChannel();
    function finish(ready) {
      port1.close();
      clearTimeout(timer);
      checking = false;
      report(ready);
    }
    const timer = setTimeout(() => finish(false), 12000);
    port1.onmessage = ({ data }) => finish(data === true);
    worker.postMessage("check-offline", [port2]);
  }
  const register = async () => {
    try {
      await workers.register("./sw.js", { updateViaCache: "none" });
      await workers.ready;
      check();
    } catch {
      if (!workers.controller) report(false);
    }
  };
  workers.addEventListener("controllerchange", check);
  document.getElementById("help").addEventListener("click", check);
  window.addEventListener("online", () =>
    workers.controller ? check() : register(),
  );
  check();
  register();
})();
