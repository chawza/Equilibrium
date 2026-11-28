/**
 * Onboarding store — drives first-launch tour, first-budget guide,
 * tag filter guide, and the keyboard-shortcut dialog (all opened from Settings → Help).
 *
 * Persist keys: eq_toured, eq_budget_guided, eq_tag_filter_guided
 * init() is NOT needed — visibility is set reactively; call
 * maybeShowTourOnLaunch() once from +layout.svelte onMount.
 */

/** The tag filter guide only appears once the user has this many budgets. */
export const TAG_FILTER_GUIDE_MIN_BUDGETS = 3;
/** ...and the opened budget uses at least this many distinct tags (otherwise filtering is pointless). */
export const TAG_FILTER_GUIDE_MIN_TAGS = 2;

class OnboardingStore {
	showTour = $state(false);
	showBudgetGuide = $state(false);
	showTagFilterGuide = $state(false);
	showShortcuts = $state(false);

	/** Set when any guide auto-opens, so at most one guide interrupts the user per launch. */
	private autoGuideShownThisLaunch = false;

	// ── Tour ─────────────────────────────────────────────────────────────────

	/** Called once on app mount. Shows the tour if the user has never seen it. */
	maybeShowTourOnLaunch() {
		if (!localStorage.getItem('eq_toured')) {
			this.showTour = true;
			this.autoGuideShownThisLaunch = true;
		}
	}

	dismissTour() {
		this.showTour = false;
		localStorage.setItem('eq_toured', 'true');
	}

	/** Settings → App Tour "Show again" */
	replayTour() {
		localStorage.removeItem('eq_toured');
		this.showTour = true;
	}

	// ── Budget guide ──────────────────────────────────────────────────────────

	/** Called from the budget form when the loaded budget's record count is known. */
	maybeShowBudgetGuide(isEmpty: boolean) {
		if (isEmpty && !localStorage.getItem('eq_budget_guided')) {
			this.showBudgetGuide = true;
			this.autoGuideShownThisLaunch = true;
		}
	}

	dismissBudgetGuide() {
		this.showBudgetGuide = false;
		localStorage.setItem('eq_budget_guided', 'true');
	}

	/** Settings → Budget Guide "Show again" */
	replayBudgetGuide() {
		localStorage.removeItem('eq_budget_guided');
		this.showBudgetGuide = true;
	}

	// ── Tag filter guide ──────────────────────────────────────────────────────

	/** Called from the budget form once the budget list and the opened budget's records are known. */
	maybeShowTagFilterGuide(budgetCount: number, distinctTagCount: number) {
		if (this.autoGuideShownThisLaunch) return;
		if (budgetCount < TAG_FILTER_GUIDE_MIN_BUDGETS || distinctTagCount < TAG_FILTER_GUIDE_MIN_TAGS) return;
		if (localStorage.getItem('eq_tag_filter_guided')) return;
		this.showTagFilterGuide = true;
		this.autoGuideShownThisLaunch = true;
	}

	/** The user found the filter on their own — never teach it afterwards. */
	markTagFilterUsed() {
		localStorage.setItem('eq_tag_filter_guided', 'true');
	}

	dismissTagFilterGuide() {
		this.showTagFilterGuide = false;
		localStorage.setItem('eq_tag_filter_guided', 'true');
	}

	/** Settings → Tag Filter Guide "Show again" */
	replayTagFilterGuide() {
		localStorage.removeItem('eq_tag_filter_guided');
		this.showTagFilterGuide = true;
	}
}

export const onboardingStore = new OnboardingStore();
