FROM wordpress:6-php8.1-apache

COPY plugins/ /usr/src/wordpress/wp-content/plugins/
COPY vendor/ /usr/src/wordpress/vendor/

RUN mkdir -p /usr/src/wordpress/wp-content/uploads && \
    chown www-data:www-data /usr/src/wordpress/wp-content/uploads

RUN chown -R www-data:www-data /usr/src/wordpress/wp-content/plugins

COPY wp-config.php /usr/src/wordpress/wp-config.php

RUN echo "BtSCTF{4cc0unt_5t0l3n_fl4g_g0tt3n}" > /flag.txt && \
    chmod 444 /flag.txt
