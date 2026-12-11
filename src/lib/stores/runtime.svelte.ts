import { commands } from '$lib/ipc';
import { unwrap } from '$lib/utils/ipc';

export type RuntimeMode = 'production' | 'dev' | 'custom';

/** Which build/database the app is running against — drives the debug indicator. */
class RuntimeStore {
	mode = $state<RuntimeMode>('production');
	dbPath = $state('');

	isDebug = $derived(this.mode !== 'production');

	async load() {
		try {
			const info = unwrap(await commands.getRuntimeInfo());
			this.mode = info.mode as RuntimeMode;
			this.dbPath = info.dbPath;
		} catch {
			// Unknown mode: stay silent rather than show a misleading badge.
		}
	}
}

export const runtimeStore = new RuntimeStore();
