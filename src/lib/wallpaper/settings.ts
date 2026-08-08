import { Boolean, Slider, type Property } from "./properties";

export function add_settings(): Property[] {
  let settings: Property[] = []

  settings.push(new Slider({
    index: 1,
    text: "Volume",
    min_value: 0,
    max_value: 100,
    step: 1,
    value: 50 
  }))

  settings.push(new Boolean({
    index: 2,
    text: "Automute",
    value: true 
  }))

  settings.push(new Boolean({
    index: 3,
    text: "Audio Processing",
    value: true 
  }))

  return settings
}