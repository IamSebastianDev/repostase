import '@bytewinter/ui/theme.css';
import { mount } from '@grainular/nord';
import { App } from './app.component.js';

mount(App, { to: document.querySelector('#app') });
