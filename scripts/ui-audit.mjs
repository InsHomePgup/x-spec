import fs from 'node:fs'
import path from 'node:path'
import { chromium } from 'playwright-core'

const URL = process.env.AUDIT_URL || 'http://127.0.0.1:5178/'
const OUT_DIR =
  process.env.AUDIT_OUT ||
  '/home/user/.gemini/antigravity-cli/brain/d7fead43-240a-4cdf-848e-456ad5938c5f/scratch/pw-audit'
const EXECUTABLE =
  process.env.CHROME_PATH ||
  '/home/user/.cache/ms-playwright/chromium-1255/chrome-linux64/chrome'

fs.mkdirSync(OUT_DIR, { recursive: true })

async function waitLoaded(page) {
  await page.locator('[data-app-window]').waitFor({ state: 'visible' })
  await page.waitForFunction(() => {
    const main = document.querySelector('[data-app-main]')
    return main && !main.textContent?.includes('正在加载')
  })
  await page.waitForTimeout(250)
}

async function setTheme(page, mode) {
  const isDark = await page.evaluate(() => document.documentElement.classList.contains('dark'))
  if ((mode === 'dark') !== isDark) {
    await page.locator('[data-app-window] button[title*="深色"], [data-app-window] button[title*="浅色"]').click()
    await page.waitForTimeout(180)
  }
}

async function setViewportPreset(page, label) {
  await page.locator('header button', { hasText: label }).click()
  await page.waitForTimeout(280)
}

async function setScenario(page, label) {
  await page.locator('header button', { hasText: label }).click()
  await waitLoaded(page)
}

async function switchTab(page, label) {
  await page.locator('[data-app-window] nav button', { hasText: label }).click()
  await page.waitForTimeout(200)
}

async function measureFrame(page) {
  return page.evaluate(() => {
    const win = document.querySelector('[data-app-window]')
    const main = document.querySelector('[data-app-main]')
    if (!win || !main) return { error: 'missing frame' }

    const mainRect = main.getBoundingClientRect()
    const cs = getComputedStyle(main)
    const contentTop = mainRect.top + parseFloat(cs.paddingTop)
    const contentBottom = mainRect.bottom - parseFloat(cs.paddingBottom)
    const contentLeft = mainRect.left + parseFloat(cs.paddingLeft)
    const contentRight = mainRect.right - parseFloat(cs.paddingRight)

    const rootChild = main.firstElementChild
    const childRect = rootChild ? rootChild.getBoundingClientRect() : null

    // Detect any vertical/horizontal clipping of visible child sections
    const overflowItems = []
    if (rootChild) {
      const blocks = rootChild.querySelectorAll('section, .xs-card')
      for (const el of blocks) {
        const r = el.getBoundingClientRect()
        if (r.width === 0 || r.height === 0) continue
        if (r.bottom > mainRect.bottom - 1 || r.right > mainRect.right - 1) {
          overflowItems.push({
            tag: el.tagName,
            text: (el.textContent || '').trim().slice(0, 32),
            bottomDiff: Math.round(r.bottom - mainRect.bottom),
            rightDiff: Math.round(r.right - mainRect.right),
          })
        }
      }
    }

    // Check titlebar nav wrapping or clipping
    const header = win.firstElementChild
    const headerRect = header.getBoundingClientRect()
    const headerOverflow = header.scrollWidth > header.clientWidth + 1
    const navButtonsWrapped = []
    for (const btn of header.querySelectorAll('nav button')) {
      const r = btn.getBoundingClientRect()
      if (r.height > 36 || r.right > headerRect.right - 1) {
        navButtonsWrapped.push({ text: btn.textContent?.trim(), h: Math.round(r.height), rightDiff: Math.round(r.right - headerRect.right) })
      }
    }

    return {
      winW: Math.round(win.getBoundingClientRect().width),
      winH: Math.round(win.getBoundingClientRect().height),
      mainScrollH: main.scrollHeight,
      mainClientH: main.clientHeight,
      mainScrollW: main.scrollWidth,
      mainClientW: main.clientWidth,
      childH: childRect ? Math.round(childRect.height) : 0,
      usableH: Math.round(contentBottom - contentTop),
      usableW: Math.round(contentRight - contentLeft),
      headerOverflow,
      navButtonsWrapped,
      overflowItems,
      vOverflow: main.scrollHeight > main.clientHeight + 1,
      hOverflow: main.scrollWidth > main.clientWidth + 1,
    }
  })
}

async function run() {
  const browser = await chromium.launch({
    executablePath: EXECUTABLE,
    headless: true,
    args: ['--no-sandbox', '--disable-setuid-sandbox', '--disable-dev-shm-usage'],
  })
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, deviceScaleFactor: 2 })

  const consoleErrors = []
  const pageErrors = []
  page.on('console', (msg) => {
    if (msg.type() === 'error') consoleErrors.push(msg.text())
  })
  page.on('pageerror', (err) => pageErrors.push(String(err)))

  await page.goto(URL, { waitUntil: 'networkidle' })
  await waitLoaded(page)

  const results = []
  const check = async (name, screenshotName = null, target = 'window') => {
    const m = await measureFrame(page)
    const ok = !m.vOverflow && !m.hOverflow && !m.headerOverflow && m.navButtonsWrapped.length === 0 && m.overflowItems.length === 0
    results.push({ name, ok, ...m })
    if (screenshotName) {
      const fp = path.join(OUT_DIR, screenshotName)
      if (target === 'window') {
        await page.locator('[data-app-window]').screenshot({ path: fp })
      } else {
        await page.screenshot({ path: fp })
      }
    }
  }

  // 1. 1080x720 Light — Desktop
  await setTheme(page, 'light')
  await setViewportPreset(page, '1080×720')
  await setScenario(page, '台式机样本')
  await switchTab(page, '硬件概览')
  await check('1080 light desktop overview', 'overview-desktop-1080-light.png')

  await switchTab(page, '详细规格')
  for (const sub of ['处理器', '显卡', '内存', '存储', '显示器', '主板与 BIOS', '网络与扩展', '操作系统']) {
    await page.locator('[data-app-main] button', { hasText: sub }).first().click()
    await page.waitForTimeout(120)
    const shot = sub === '内存' ? 'details-memory-1080-light.png' : sub === '存储' ? 'details-storage-1080-light.png' : null
    await check(`1080 light desktop details:${sub}`, shot)
  }

  await switchTab(page, '快速跑分')
  await check('1080 light desktop benchmark', 'benchmark-desktop-1080-light.png')

  // Open Formula Modal
  await page.locator('[data-app-main] button', { hasText: '算法' }).click()
  await page.waitForTimeout(180)
  await page.screenshot({ path: path.join(OUT_DIR, 'modal-formula-1080-light.png') })
  await page.locator('.fixed button').first().click()
  await page.waitForTimeout(150)

  await switchTab(page, '实时与散热')
  await check('1080 light desktop vitals', 'vitals-desktop-1080-light.png')

  // Open Export Modal
  await page.locator('[data-app-window] button', { hasText: '导出配置图' }).click()
  await page.waitForTimeout(180)
  await page.screenshot({ path: path.join(OUT_DIR, 'modal-export-1080-light.png') })
  await page.locator('.fixed button').first().click()
  await page.waitForTimeout(150)

  // Open Settings Modal
  await page.locator('[data-app-window] button[aria-label="打开设置"]').click()
  await page.waitForTimeout(180)
  await page.screenshot({ path: path.join(OUT_DIR, 'modal-settings-1080-light.png') })
  await page.locator('.fixed button').first().click()
  await page.waitForTimeout(150)

  // 2. 1080x720 Light — Laptop
  await setScenario(page, '14" 轻薄本')
  await switchTab(page, '硬件概览')
  await check('1080 light laptop overview', 'overview-laptop-1080-light.png')
  await switchTab(page, '详细规格')
  for (const sub of ['电池', '内存', '网络与扩展']) {
    await page.locator('[data-app-main] button', { hasText: sub }).first().click()
    await page.waitForTimeout(120)
    await check(`1080 light laptop details:${sub}`, sub === '电池' ? 'details-battery-1080-light.png' : null)
  }

  // 3. 960x640 Light & Dark — Desktop & Laptop (Strict Minimum Viewport)
  await setViewportPreset(page, '960×640 最小')
  for (const [mode, scen, tag] of [
    ['light', '台式机样本', 'desktop-960-light'],
    ['dark', '14" 轻薄本', 'laptop-960-dark'],
  ]) {
    await setTheme(page, mode)
    await setScenario(page, scen)
    for (const [tab, slug] of [
      ['硬件概览', 'overview'],
      ['详细规格', 'details'],
      ['快速跑分', 'benchmark'],
      ['实时与散热', 'vitals'],
    ]) {
      await switchTab(page, tab)
      await check(`960 ${mode} ${scen} ${tab}`, `${slug}-${tag}.png`)
    }
  }

  await browser.close()

  let fails = 0
  for (const r of results) {
    const flag = r.ok ? 'PASS' : 'FAIL'
    if (!r.ok) fails += 1
    console.log(
      `${flag} | ${r.name.padEnd(36)} | main ${r.mainScrollH}/${r.mainClientH}h ${r.mainScrollW}/${r.mainClientW}w | child=${r.childH} usable=${r.usableH} | hdrOvf=${r.headerOverflow} wrap=${r.navButtonsWrapped.length} clip=${r.overflowItems.length}`,
    )
    if (r.overflowItems.length > 0) console.log('   clips:', JSON.stringify(r.overflowItems))
    if (r.navButtonsWrapped.length > 0) console.log('   wrapped:', JSON.stringify(r.navButtonsWrapped))
  }

  console.log(`\nCONSOLE_ERRORS=${consoleErrors.length} PAGE_ERRORS=${pageErrors.length}`)
  if (consoleErrors.length) console.log('consoleErrors:', consoleErrors)
  if (pageErrors.length) console.log('pageErrors:', pageErrors)
  console.log(`SCREENSHOTS=${OUT_DIR}`)
  if (fails > 0 || consoleErrors.length > 0 || pageErrors.length > 0) {
    process.exit(1)
  }
}

run().catch((err) => {
  console.error(err)
  process.exit(1)
})
