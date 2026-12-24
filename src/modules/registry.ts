import { clipboardModule } from "./clipboard";
import { portsModule } from "./ports";
import { systemModule } from "./system";
import { translateModule } from "./translate";
import { utilitiesModule } from "./utilities";
import type { DevModule } from "./types";

export const modules: DevModule[] = [portsModule, systemModule, clipboardModule, translateModule, utilitiesModule];
