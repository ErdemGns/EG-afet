import './app.css';
import { mount } from 'svelte';
import App from './App.svelte';
import { initSettings } from '$lib/stores/settings.svelte';
// Kayıtlı yazdırma yönü (@page) tüm yazdır düğmelerine açılışta uygulanır
import '$lib/stores/print.svelte';

initSettings();
const app = mount(App, { target: document.getElementById('app')! });
export default app;
