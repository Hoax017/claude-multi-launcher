import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./index.css";
import App from "./App";
import { TrayPopup } from "./components/TrayPopup";

const isTrayPopup = new URLSearchParams(window.location.search).get("view") === "tray";
if (isTrayPopup) document.documentElement.classList.add("tray-popup");

createRoot(document.getElementById("root")!).render(
  <StrictMode>{isTrayPopup ? <TrayPopup /> : <App />}</StrictMode>
);
