import { mount } from 'svelte'
import App from './App.svelte'
import './style.css'

const settings = JSON.parse(document.getElementById('settings').textContent)
document.title = 'Search · ' + settings.name
mount(App, { target: document.body, props: settings })
