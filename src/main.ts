import { mount } from "svelte";
import App from "./App.svelte";
import "./app.css";
import { useRegion } from "./lib/formats.svelte";
import { systemRegion } from "./lib/trainer";

// The app starts without a region if it cannot be read.
useRegion(await systemRegion().catch(() => null));
mount(App, { target: document.getElementById("app")! });
