import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { FOfficeApp } from "./App.js";
import "./app.css";
import { exchangeBootstrapFromHash } from "./store/api.js";
import { eventStore } from "./store/event-store.js";

async function boot() {
  await exchangeBootstrapFromHash();
  eventStore.start();
  const rootEl = document.getElementById("root");
  if (!rootEl) return;
  createRoot(rootEl).render(
    <StrictMode>
      <FOfficeApp />
    </StrictMode>,
  );
}

void boot();
