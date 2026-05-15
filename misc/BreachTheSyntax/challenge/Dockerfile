FROM php:8.2-apache

COPY BreachTheSyntax.php /var/www/html/index.php

RUN chown -R www-data:www-data /var/www/html \
    && chmod -R 755 /var/www/html

EXPOSE 80
