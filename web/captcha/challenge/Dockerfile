FROM python:3.12-slim

COPY ./app /app
COPY ./requirements.txt /tmp/requirements.txt

WORKDIR /app
RUN pip install -r /tmp/requirements.txt
RUN pip install gunicorn

EXPOSE 5000

CMD ["gunicorn", "--workers", "3", "--bind", "0.0.0.0:5000", "main:app"]