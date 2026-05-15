SOLUTION:
1. Starting point: web page, vulnerable to react2shell exploit (CVE-2025-55182)
2. Exploit vulnerability to spawn a shell to gain access to the system
3. Explore system -> find credentials in database
4. Extract information and break the hash
5. Use credentials to login via ssh
6. Check tasks in /etc/crontab
7. Inject a command (ex. echo "chmod +s /bin/bash" >> /opt/scripts/backup.sh) and wait for update
8. Execute Bash with root privilages and read the flag
