#!/bin/bash

echo '同步 opencode 到 ssd'
rsync -av .opencode docs/ssd/.opencode/ >/dev/null 2>&1 && echo '同步 opencode 到 ssd 成功' || echo '同步 opencode 到 ssd 失败'
echo '同步 specify 到 ssd'
rsync -av .specify docs/ssd/.opencode/ >/dev/null 2>&1 && echo '同步 specify 到 ssd 成功' || echo '同步 specify 到 ssd 失败'
echo '同步 specs 到 ssd'
rsync -av specs/ docs/ssd/specs/ >/dev/null 2>&1 && echo '同步 specs 到 ssd 成功' || echo '同步 specs 到 ssd 失败'