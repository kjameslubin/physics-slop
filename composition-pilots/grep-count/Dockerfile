FROM python:3.14-slim
ENV PYTHONDONTWRITEBYTECODE=1 OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1
RUN python -m pip install --disable-pip-version-check --no-cache-dir --only-binary=:all: numpy==2.4.1 \
    && command -v grep && command -v wc
WORKDIR /pilot
COPY observed-ops/ observed-ops/
COPY grep-count/ grep-count/
RUN chmod -R a+rX /pilot
USER 65534:65534
ENTRYPOINT ["python","-B","grep-count/container_run.py"]
