#!/bin/sh
ADMIN_PASSWORD=$(node -e "console.log(require('crypto').randomBytes(16).toString('hex'))")
FLAG='BtSCTF{(global.get_$flag)_1488139f}'
export FLAG
export ADMIN_PASSWORD
node bot.js &
node server.js
