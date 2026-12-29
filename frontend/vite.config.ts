import { readFileSync } from "node:fs";
import { defineConfig } from "vite";
import solid from "vite-plugin-solid";

export default defineConfig({
  plugins: [
    solid(),
    {
      name: "local-swagger",
      generateBundle() {
        for (const name of ["swagger-ui.css", "swagger-ui-bundle.js", "LICENSE", "NOTICE"]) {
          this.emitFile({
            type: "asset",
            fileName: "swagger/" + name,
            source: readFileSync("node_modules/swagger-ui-dist/" + name),
          });
        }
        this.emitFile({
          type: "asset",
          fileName: "swagger/init.js",
          source: 'SwaggerUIBundle({url:"/openapi.json",dom_id:"#swagger-ui",validatorUrl:null,persistAuthorization:false});',
        });
      },
    },
  ],
});
