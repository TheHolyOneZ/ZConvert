import React from "react";
import ReactDOM from "react-dom/client";
import "@fontsource-variable/libre-franklin/wght.css";
import "@fontsource-variable/red-hat-mono/wght.css";
import "./styles/globals.css";
import App from "./App";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
