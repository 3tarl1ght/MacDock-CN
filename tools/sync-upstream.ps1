# 从上游 GodrezJr2/MacDock 增量拉取并合并到当前分支，冲突时停下并提示要处理哪几个文件。
#   pwsh tools/sync-upstream.ps1           # 合并上游 master 到当前分支
#   pwsh tools/sync-upstream.ps1 -Check    # 只看上游有哪些新提交，不动工作区
#   pwsh tools/sync-upstream.ps1 -Rebase   # 想保持线性历史时用 rebase（冲突会更多）
param(
    [string]$Upstream = "https://github.com/GodrezJr2/MacDock.git",
    [string]$Branch = "master",
    [switch]$Check,
    [switch]$Rebase
)

$ErrorActionPreference = "Stop"

if ((git remote) -notcontains "upstream") {
    Write-Host "添加远程 upstream -> $Upstream"
    git remote add upstream $Upstream
} else {
    git remote set-url upstream $Upstream
}

git fetch --tags upstream
$new = @(git log --oneline "HEAD..upstream/$Branch")
if ($new.Count -eq 0) {
    Write-Host "已是最新：上游没有新提交。"
    return
}

Write-Host "上游有 $($new.Count) 个新提交："
$new | ForEach-Object { Write-Host "  $_" }
if ($Check) { return }

if (git status --porcelain) {
    throw "工作区有未提交的改动，先 commit 或 stash 再同步。"
}

if ($Rebase) { git rebase "upstream/$Branch" } else { git merge --no-edit "upstream/$Branch" }

if ($LASTEXITCODE -ne 0) {
    Write-Host ""
    Write-Host "合并冲突。按 README「跟随上游更新」处理这几处：" -ForegroundColor Yellow
    Write-Host "  Cargo.toml      版本号保持 <上游版本>-cn<N>"
    Write-Host "  CHANGELOG.md    两边都在顶部加小节，保留两段"
    Write-Host "  README.md       中文版，保留并补译上游新增内容"
    Write-Host "  README.upstream.md  用上游最新 README.md 整份替换"
    Write-Host "  src/update.rs   更新源保留 3tarl1ght/macdock-chinese"
    Write-Host "  src/i18n.rs     上游新增的字符串补中文条目"
    exit 1
}

Write-Host "合并完成。先 cargo build --release 验证，再 git push origin $Branch。" -ForegroundColor Green