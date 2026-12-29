#!/bin/bash

echo '同步 opencode 到 sdd'
rsync -av .opencode docs/sdd/.opencode/ >/dev/null 2>&1 && echo '同步 opencode 到 sdd 成功' || echo '同步 opencode 到 sdd 失败'
echo '同步 specify 到 sdd'
rsync -av .specify docs/sdd/.specify/ >/dev/null 2>&1 && echo '同步 .specify 到 sdd 成功' || echo '同步 specify 到 sdd 失败'
echo '同步 specs 到 sdd'
rsync -av specs/ docs/sdd/specs/ >/dev/null 2>&1 && echo '同步 specs 到 sdd 成功' || echo '同步 specs 到 sdd 失败'