FROM python:3.14-slim
ENV PYTHONDONTWRITEBYTECODE=1 PYTHONUNBUFFERED=1 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
RUN python -m pip install --no-cache-dir --disable-pip-version-check --only-binary=:all: numpy==2.4.1 \
    && for cmd in ls find cat grep wc sh; do command -v "$cmd" >/dev/null || exit 1; done
WORKDIR /experiment
COPY episodes.py machine.py vocabulary.py training.py run.py verify.py container_run.py ./
RUN chmod 0444 /experiment/*.py
USER 65534:65534
ENTRYPOINT ["python", "-B", "container_run.py"]
