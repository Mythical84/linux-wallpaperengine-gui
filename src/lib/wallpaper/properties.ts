export class Property {
	index: number
  text: string

	constructor(index: number, text: string) {
		this.index = index
    this.text = text
	}
}

export class Boolean extends Property {
	value: boolean
	
	constructor(json: any) {
		super(json.index, json.text)
		this.value = json.value
	}
}

export class Slider extends Property {
  min: number
  max: number
  step: number
  value: number

  constructor(json: any) {
    super(json.index, json.text)
    this.min = json.min_value
    this.max = json.max_value
    this.step = json.step
    this.value = json.value
  }
}