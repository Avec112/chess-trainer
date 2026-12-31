import { mount } from "svelte";
import App from "./App.svelte";
import "./app.css";
import { useRegion } from "./lib/formats.svelte";
import { chosenRegion, systemRegion } from "./lib/trainer";

// Before the app is shown, so that nothing changes form. If one cannot be read, the other still counts.
useRegion(...(await Promise.all([systemRegion().catch(() => null), chosenRegion().catch(() => "")])));
mount(App, { target: document.getElementById("app")! });
