# /qa — measure, reproduce, tune

Skip unrelated sections. Report in chat or a requested `docs/QA.md` with build ID, device, browser, seed, inputs, expected/actual, severity and evidence path. Distinguish pass, fail and untested. Reproduce on the exported build. Keep one variable per tuning experiment.

## Balance

Use `data/balance.csv` for balance tasks only. For positive damage and interval, damage=max(1,raw−armor), hits=ceil(hp/damage), time to kill=(hits−1)×interval assuming an immediate guaranteed first hit. Net coins/run=reward−cost. Runs to buy from zero=ceil(price/net) for positive net, otherwise unreachable for positive price. Flag impossible purchases and one-shot outliers.

```csv
enemy,hp,raw,armor,interval_s,hits,ttk_s,reward,cost,price,runs
mite,20,8,2,0.5,4,1.5,10,2,40,5
guard,48,10,2,0.6,6,3.0,15,5,40,4
```

Compare predicted TTK with median observed over 20 seeded fights. Model misses and travel separately. Check economy after losses, repeated rewards and retries.

## Web smoke test

Delegate to installed Playwright tooling for HTML5, WebGL and browser UI. Supply the served URL, start action, canvas selector, budgets and evidence destination. Without automation mark pending. Save `tests/slice.spec.ts` only when requested. Use a QA build only. Its adapter must set canvas data-ready="true" after the first playable draw, initialize data-frames and data-jumps to "0", increment frames after each actual rendered frame and jumps only on accepted jumps. Bridge exported engines through a web host adapter. Start grounded. Use a stable nonblank reference screenshot for visual regressions when available.

```typescript
import { expect, test, type Page } from "@playwright/test";

function observeErrors(page: Page): string[] {
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", message => {
    if (message.type() === "error") errors.push(message.text());
  });
  return errors;
}

async function measureFps(canvas: HTMLCanvasElement): Promise<number> {
  const first = Number(canvas.dataset.frames);
  const start = performance.now();
  await new Promise<void>(resolve => setTimeout(resolve, 2000));
  return (Number(canvas.dataset.frames) - first) * 1000 / (performance.now() - start);
}

test("playable slice", async ({ page }, info) => {
  const errors = observeErrors(page);
  await page.goto(process.env.GAME_URL ?? "http://127.0.0.1:8080/", {
    waitUntil: "domcontentloaded"
  });
  const canvas = page.locator("canvas").first();
  await expect(canvas).toBeVisible();
  await expect(canvas).toHaveAttribute("data-ready", "true");
  const loadMs = await page.evaluate(() => performance.now());
  expect(loadMs).toBeLessThan(5000);
  await canvas.click();
  await expect(canvas).toHaveAttribute("data-jumps", "0");
  await page.keyboard.press("Space");
  await expect(canvas).toHaveAttribute("data-jumps", "1");
  const fps = await canvas.evaluate(measureFps);
  await info.attach("frame", { body: await canvas.screenshot(), contentType: "image/png" });
  await info.attach("metrics", { body: JSON.stringify({ loadMs, fps, errors }), contentType: "application/json" });
  expect(errors).toEqual([]);
  expect(fps).toBeGreaterThanOrEqual(50);
});
```

The load sample includes automation delay. Set thresholds before testing on comparable hardware. Review the frame for blank output. Repeat five cold starts and report worst load and lowest sample. For mobile also test touch, background/resume and thermal throttling on physical devices.

## Domain regression

For the /arch Locomotion contract use Godot 4 with GUT installed. If writing tests, use `test/unit/test_locomotion.gd` and run it in GUT.

```gdscript
extends GutTest

func test_apex_and_landing() -> void:
    var motion: Locomotion = Locomotion.new()
    assert_eq(motion.resolve(false, -1.0), Locomotion.Mode.RISING)
    assert_eq(motion.resolve(false, 0.0), Locomotion.Mode.FALLING)
    assert_eq(motion.resolve(true, 0.0), Locomotion.Mode.GROUNDED)
```

For Unity Test Framework use an EditMode test assembly referencing the gameplay assembly. Run in Test Runner.

```csharp
using NUnit.Framework;

public sealed class LocomotionTests
{
    [Test]
    public void RepeatedFallPublishesOneChange()
    {
        var motion = new Locomotion();
        int changes = 0;
        motion.Changed += (previous, current) => changes++;
        motion.Resolve(false, 0f);
        Assert.AreEqual(Locomotion.Mode.Falling, motion.Resolve(false, 1f));
        Assert.AreEqual(1, changes);
    }
}
```

## Studio Visual & Presentation Gate (Tests ≠ Done)

Passing unit tests and static analysis is **necessary, never sufficient**. Before signing off any playable vertical slice or release candidate:
1. Run `gda validate`, `gda analyze --strict` and `gda slop --strict` (using `.gda-index.json` when available) and record exact exit codes.
2. Capture **real rendered screenshots** from the live engine (Vulkan/DirectX/Metal/Playwright canvas) across opening, combat/core interaction, traversal and win/loss states.
3. Inspect each capture with `technical-artist` + `shader-vfx-artist` + `level-designer` criteria: confirm zero coder-art placeholders (`ColorRect`/unlit boxes unless explicitly locked as graybox), clean alpha/chroma edges, readable silhouettes and lighting contrast, non-clipped HUD, and reachable platform/wall geometry.
4. Verify `sound-designer` audio buses, seamless ambience loop, SFX variation and mute readability (`M`), plus reduced-motion mode (`V`) if applicable.
5. Report play, visuals, sound and runtime separately as pass, fail or untested. Include time to first action, completions/attempts, HUD evidence and p95 vs target. Keep missing evidence explicit.

Block release on crashes, lost progress, broken slice paths or unaddressed visual/presentation defects. Record failing task in Blocker or route verified builds to /security.

For PNG projects with the assets subcommand, capture `gda assets ROOT --strict --sarif` and record the exit code. Distinguish profile violations from decode failures. Report skipped links and empty coverage. Do not treat memory estimates as GPU measurements.
