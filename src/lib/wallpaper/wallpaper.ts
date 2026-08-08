import type { Property } from "./properties"
import { add_settings } from "./settings"

export class Wallpaper {
  public description: string
  public properties: string[]
  public settings: Property[]
  public title: string
  public preview: string
  public id: number 

  constructor(project_json: any, id: string, preview: string) {
    this.description = project_json.description;
    this.title = project_json.title;
    this.properties = [];
    this.settings = add_settings();
    this.id = parseInt(id)
    this.preview = preview

    if (project_json.general !== undefined && project_json.general.properties !== undefined) {
      for (const key in project_json.general.properties) {
        this.properties.push(project_json.general.properties[key])
      }
    }

  }
}