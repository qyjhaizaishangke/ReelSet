import { test, expect, open } from "nsh/test";

test("overview renders and command palette opens via Ctrl+K and closes via Esc", async () => {
  const app = await open(".", { platform: "windows" });
  expect(app.texts()).toContain("把散落各处的灵感，收进一座映集。");
  await app.keyboard.press("mod+k");
  expect(app.texts()).toContain("本地索引 · 即时响应");
  await app.keyboard.press("escape");
  expect(app.texts()).not.toContain("本地索引 · 即时响应");
});

test("sidebar navigation and settings tabs work", async () => {
  const app = await open(".", { platform: "windows" });
  await app.press("全部媒体");
  expect(app.texts()).toContain("所有已纳入索引的媒体文件，原文件始终保留在磁盘原位");
  await app.press("设置");
  expect(app.texts()).toContain("已添加的管理目录");
  await app.press("文件类型与规则");
  expect(app.texts()).toContain(".webp");
});

test("add directory modal opens and cancels without errors", async () => {
  const app = await open(".", { platform: "windows" });
  await app.press("＋ 添加管理目录");
  expect(app.texts()).toContain("添加管理目录");
  await app.press("取消");
  expect(app.texts()).not.toContain("添加并开始扫描");
});
