[![Review Assignment Due Date](https://classroom.github.com/assets/deadline-readme-button-22041afd0340ce965d47ae6ef1cefeee28c7c493a6346c4f15d667ab976d596c.svg)](https://classroom.github.com/a/VT9bB7CI)

# Autor
**Nombre:** Julián Álvarez  
**Padrón:** 110825  

# ✈️ Análisis Concurrente de Vuelos en Rust (Modelo Fork-Join)

## Introducción
El objetivo de este trabajo es implementar una aplicación en **Rust** que procese información de vuelos utilizando el modelo **Fork-Join**.  
El programa analiza datasets de vuelos de Estados Unidos para extraer métricas relevantes anuales, aplicando transformaciones concurrentes sobre grandes volúmenes de datos (mínimo 4 GB).

El sistema permite parametrizar:
- El número de hilos utilizados.
- El rango de años a procesar.
- El directorio donde se encuentran los archivos CSV.

---

## Dataset Utilizado
**Nombre:** Air Flight Dataset  
**Fuente:** [Kaggle - Flight Delay Dataset 2018–2022](https://www.kaggle.com/datasets/robikscube/flight-delay-dataset-20182022)

El dataset contiene información completa de vuelos de Estados Unidos desde enero de 2018, incluyendo detalles de aerolíneas y aeropuertos.  
Está diseñado para permitir análisis predictivos y comparativos, tales como:
- Identificación de vuelos que podrían ser cancelados o retrasados.  
- Estimación de la magnitud de los retrasos.  
- Comparación de aerolíneas y aeropuertos según su puntualidad y eficiencia.

Para este proyecto se utilizaron los archivos del tipo `Combined_Flights_XXXX.csv`, donde `XXXX` indica el año (por ejemplo, `2018`, `2019`).  
Cada archivo consolida la información de todos los meses del año, y cada registro representa un vuelo individual con sus datos más relevantes.

### Campos clave extraídos
- Fecha y mes del vuelo.  
- Aerolínea operativa (*Marketing Airline*).  
- Aeropuertos de origen y destino.  
- Retrasos de salida y llegada.  
- Estado de cancelación del vuelo.  

> **Nota:** se consideran dos tipos de retrasos:
> - **Retraso de salida (Departure Delay):** diferencia entre la hora de salida programada y la real.  
> - **Retraso de llegada (Arrival Delay):** diferencia entre la hora de llegada programada y la real.

## Lectura de Archivos CSV y Paralelismo

Los archivos CSV utilizados son **line-based**, es decir, cada registro ocupa exactamente una línea de texto.  
Si se intentara leer un mismo archivo de forma concurrente dividiéndolo por **rangos de bytes**, surgirían problemas:  
- Asegurar que cada hilo comience al inicio de una línea y termine al final de otra (buscando el siguiente `\n`).
- Manejar el encabezado solo una vez.
- Coordinar el uso de descriptores de archivo y *seek*.
Este manejo de **offsets y bordes de línea** añade complejidad, incrementa el riesgo de errores y reduce la claridad del código.

---

### Estrategia Adoptada
Dado que el dataset ya se encuentra previamente dividido en archivos por año, se optó por procesar los archivos en paralelo, asignando cada archivo a un hilo independiente. En cada hilo se realiza una lectura **secuencial** del archivo CSV, pero **procesando los datos en paralelo por chunks** (bloques de líneas) utilizando la librería [`rayon`](https://crates.io/crates/rayon).
Este enfoque se caracteriza por:
- **Lectura secuencial eficiente:**  
  Minimiza *syscalls* y aprovecha el *prefetch* del OS y la localidad del disco 
- **Control explícito del uso de memoria:**  
  El tamaño del chunk define el uso máximo de RAM, útil para datasets grandes (≥4GB).
- **Menos casos límite y código más seguro:**  
  No hay que recomponer líneas partidas ni coordinar *seeks* entre hilos.
- **Paralelismo donde importa:**
  Parsing y agregaciones (CPU work) se ejecutan en paralelo con Rayon.

Los resultados parciales obtenidos por chunk se combinan para generar las métricas completas de cada año. Luego, el hilo principal recopila los resultados anuales y los imprime en orden cronológico, mostrando el top 3 de cada año para cada transformación. De esta manera, se pueden visualizar fácilmente las tendencias y compararlas entre diferentes períodos.

---

## Transformaciones aplicadas: análisis detallado

El análisis de los datasets de vuelos se centra en tres dimensiones principales: **retrasos por aerolínea**, **confiabilidad de aeropuertos** y **conectividad de aeropuertos**.

---

### Top 3 aerolíneas por promedio de retraso mensual

**Objetivo:**  
Identificar las aerolíneas con mayores retrasos promedio por mes, considerando únicamente vuelos operados y no cancelados.

**Metodología:**

1. Se calcula el **promedio de retraso en llegada** por aerolínea y mes.
2. Se calcula la **desviación estándar** de los retrasos para evaluar la consistencia de cada aerolínea.
3. Se filtra para obtener el **Top 3 mensual**, mostrando las aerolíneas con mayor impacto en retrasos.

**Interpretación:**

- La **media de retraso** permite comparar la eficiencia general de las aerolíneas.
- La **desviación estándar** indica la regularidad del desempeño: una desviación alta señala que la aerolínea tiene vuelos muy impredecibles.
- Este análisis es útil para **pasajeros, aeropuertos y reguladores**, ya que permite identificar patrones de retraso sistemático y aerolíneas que requieren atención operativa.

### Top 3 aeropuertos por confiabilidad

**Objetivo:**  
Evaluar la confiabilidad de cada aeropuerto combinando **retrasos en salida** y **cancelaciones**, para identificar aeropuertos más eficientes y consistentes.

**Metodología:**

1. **Retrasos promedio en salida:**  
Se suman todos los retrasos de los vuelos salientes de cada aeropuerto y se divide entre la cantidad de vuelos considerados.  
- Los retrasos negativos indican vuelos que salieron antes de lo programado (salidas adelantadas).  
- Por ello, el promedio puede ser negativo si los vuelos tienden a salir antes de la hora prevista.

2. **Tasa de cancelación:**  
Porcentaje de vuelos cancelados respecto al total de vuelos programados desde cada aeropuerto.

3. **Cálculo del score de confiabilidad:**  
Se combina el retraso promedio y la tasa de cancelación usando una fórmula ponderada, por ejemplo:  score = 0.7 ⋅ avg_delay + 0.3 ⋅ (cancel_rate×100)
- El retraso promedio puede ser negativo, mientras que la cancelación siempre es positiva.  
- Un aeropuerto con vuelos adelantados y sin cancelaciones puede obtener un score negativo.

**Interpretación:**  
Esta métrica permite **comparar aeropuertos y detectar hubs** que operan con eficiencia superior al estándar.

### Top 3 aeropuertos por conectividad

**Objetivo:**  
Determinar los aeropuertos con mayor cantidad de destinos únicos, identificando hubs estratégicos dentro de la red aérea.

**Metodología:**

1. Para cada aeropuerto de origen, se construye un conjunto de **destinos distintos alcanzables**.  
2. Se cuenta el **número total de destinos** para cada aeropuerto.  
3. Se seleccionan los **3 aeropuertos con mayor conectividad**, reflejando su importancia en la red de vuelos nacionales e internacionales.

**Interpretación:**  
Una conectividad alta indica que el aeropuerto tiene un papel central en la **logística aérea**, facilitando transbordos y opciones de vuelo.  
Esta métrica es crucial para **planificación de rutas, optimización de operaciones** y estrategias de expansión de aerolíneas.

---

### Relevancia general de las transformaciones

- **Retrasos promedio y desviación estándar:** Informan sobre la eficiencia operativa y regularidad de aerolíneas.  
- **Score de confiabilidad:** Combina retrasos y cancelaciones para evaluar el desempeño de aeropuertos de manera integral.  
- **Conectividad:** Permite identificar hubs estratégicos y evaluar la complejidad de la red aérea.

### Comando de ejecución

El programa se compila y ejecuta usando Cargo en **modo release** para optimizar el rendimiento:

```bash
cargo run --release -- <threads> <from_year> <to_year> [dir]
```

| Parámetro  | Descripción |
|------------|-------------|
| threads    | Número de hilos que se utilizarán para el procesamiento concurrente. |
| from_year  | Año inicial del rango de datos a procesar (por ejemplo, 2018). |
| to_year    | Año final del rango de datos a procesar (inclusive). |
| dir (opcional) | Directorio donde se encuentran los archivos CSV combinados. Por defecto se asume `data`. |

**Ejemplo de ejecución:**

```bash
cargo run --release -- 4 2018 2019 data/
```

Se procesarán los archivos del año 2018 y 2019 usando 4 hilos, leyendo los CSV ubicados en data/.

## Consideraciones sobre los hilos

El programa utiliza la librería **Rayon** para aplicar el modelo **Fork-Join**, donde cada archivo se procesa de forma independiente en distintos hilos. Esto permite paralelizar la carga y transformación de datos, maximizando la utilización del CPU.

Los datos se dividen en **chunks** y cada hilo realiza las transformaciones de manera concurrente. Es posible procesar un rango específico de años (`from_year` → `to_year`).

---

## Análisis de Performance

### Metodología de medición

Los experimentos se realizaron variando el número de hilos (threads) para observar cómo influye el paralelismo en la ejecución.

Para analizar el rendimiento del programa se utilizó el siguiente comando:

```bash
/usr/bin/time -v cargo run --release -- <N_HILOS> 2018 2021 data/
```

La opción `-v` de `time` proporciona métricas detalladas: tiempo real de ejecución, tiempo de CPU (user y system), uso de memoria, I/O de archivos, page faults y switches de contexto. Se realizaron ejecuciones con 1, 2 y 4 hilos, procesando los datasets completos de 2018 y 2021. Los datos obtenidos permiten evaluar escalabilidad, speedup, eficiencia y consumo de recursos.

#### Resultados de ejecución promedio

Las pruebas se realizaron en una computadora personal con procesador Intel Core de 4 núcleos y almacenamiento SSD. El sistema operativo utilizado fue Ubuntu bajo WSL2 en Windows

| Hilos | Tiempo real (s) | User time (s) | System time (s) | Memoria máx (MB) |
|-------|----------------|---------------|----------------|-----------------|
| 1     | 29.67          | 23.19         | 5.42           | 40.2            |
| 2     | 18.26          | 28.56         | 4.53           | 73.4            |
| 4     | 12.39          | 36.09         | 5.40           | 128.1           |

Los valores corresponden al promedio de 5 ejecuciones independientes realizadas para cada configuración de hilos, a fin de reducir el impacto de fluctuaciones del sistema.

#### Interpretación de métricas

- **Tiempo real:** Disminuye significativamente al aumentar los hilos (de 29.67 s a 12.39 s), mostrando un buen aprovechamiento del paralelismo. Sin embargo, la mejora no es lineal: al duplicar los hilos, el tiempo no se reduce exactamente a la mitad, lo que refleja el overhead de sincronización y los cuellos de botella en lectura de disco
- **User time:** Crece con el número de hilos (de 23.19 s a 36.09 s), lo que indica que el programa está utilizando más CPU total al paralelizar
- **System time:** Se mantiene relativamente estable (en torno a 5 s), lo que sugiere que el coste del sistema operativo (manejo de archivos, hilos, etc.) no escala de forma significativa con el número de hilos. 
- **Memoria:** crece con el número de hilos, dado que cada hilo carga y procesa su parte del dataset.

### Gráficos de rendimiento

**Tiempo real vs número de hilos:**  
Se observa una reducción notable del tiempo real al aumentar los hilos.  
Con 4 hilos, el tiempo real se reduce un 58% del tiempo con 1 hilo. Este gráfico permite visualizar claramente la escalabilidad del programa.

![Tiempo real vs número de hilos](Imagenes/TiempoHilos.png)

Para evaluar el efecto del paralelismo se utilizan dos métricas clave:

**Speedup:** mide cuánto se acelera la ejecución del programa al usar múltiples hilos en comparación con un solo hilo.

Speedup(N) = T_1 / T_N

donde:  
- \(T_1\) = tiempo real con 1 hilo  
- \(T_N\) = tiempo real con N hilos

| Hilos | Speedup |
|-------|---------|
| 1     | 1.00    |
| 2     | 1.61    |
| 4     | 2.37    |

![Speedup vs Hilos](Imagenes/SpeedUp.png)

Con 4 hilos:
Speedup(4)= 2.37
Esto significa que el programa es ~2.4 veces más rápido con 4 hilos que con 1 hilo.


Eficiencia: mide qué tan bien se aprovechan los hilos disponibles, es decir, qué proporción del tiempo de CPU adicional contribuye realmente a acelerar el programa.
 Eficiencia(N)=Speedup(N)/N

| Hilos | Eficiencia |
|-------|------------|
| 1     | 1.00       |
| 2     | 0.80       |
| 4     | 0.59       |

![Eficiencia](Imagenes/eficiencia.png)

Con 1 hilo, la eficiencia es del 100%, por definición.
Con 2 hilos, la eficiencia baja al 82%, lo cual indica que el trabajo se reparte de forma efectiva entre los dos hilos, aunque parte del tiempo se pierde en sincronización y lectura de disco.
Con 4 hilos, la eficiencia desciende al 60%, mostrando que el incremento de hilos ya no se traduce en mejoras proporcionales. Esto refleja el overhead de coordinación, la competencia por el acceso al disco y posibles cuellos de botella en la lectura de los CSV.

La escalabilidad es buena, ya que como vimos el tiempo real con 4 hilos cae a casi un tercio del tiempo secuencial. Sin embargo, la eficiencia decrece a medida que se agregan hilos, mostrando el impacto del I/O bound del programa y los costos de sincronización. 

## Consumo de memoria por número de hilos

Esta sección permite comparar de forma clara cómo varía la memoria máxima utilizada por el programa al aumentar el número de hilos.

| Hilos | Memoria máx (MB) |
|-------|-----------------|
| 1     | 40.192          |
| 2     | 73.408          |
| 4     | 128.128         |

![Memoria vs Hilos](Imagenes/memoriaHilos.png)

La memoria crece aproximadamente de forma lineal con el número de hilos.
Esto es esperable: cada hilo carga su propio dataset parcial y mantiene estructuras internas para el cálculo. Con 4 hilos, el programa usa ~128 MB, aún dentro de límites razonables considerando que se están procesando archivos CSV de gran tamaño.

## Conclusiones del análisis de performance

### Escalabilidad
Los resultados muestran que el programa se beneficia del paralelismo:
- Con 2 hilos, el tiempo real se reduce de 29.6 s a 18.3 s (≈38 % menos).
- Con 4 hilos, baja aún más a 12.4 s (≈58 % menos respecto a 1 hilo).
- Esto indica que el trabajo se distribuye entre los núcleos, pero el speedup (1.6× con 2 hilos y 2.4× con 4 hilos) está limitado por la naturaleza I/O-bound del procesamiento de CSV.
- La eficiencia disminuye a medida que aumentan los hilos (de 100 % → 80 % → 59 %), mostrando que parte del tiempo se pierde en coordinación, parsing y espera de I/O. Aun así, la reducción del tiempo total a menos de la mitad con 4 hilos evidencia una buena escalabilidad práctica.

### Uso de CPU y memoria
- El uso de CPU aumenta casi linealmente (95% → 181% → 378%), mostrando que los hilos aprovechan bien los cores.
- La memoria crece aproximadamente de forma lineal con los hilos: 40 MB → 73 MB → 128 MB, lo cual es esperado dado que cada hilo carga su dataset parcial.
- Los gráficos de barras y líneas permiten visualizar de forma clara la relación entre número de hilos, tiempo de ejecución y consumo de recursos.

### Limitaciones detectadas
- La lectura de archivos grandes limita la mejora de paralelismo; es un programa I/O-bound más que puramente CPU-bound.
- La eficiencia cae al pasar de 2 a 4 hilos, lo que sugiere que el disco o el sistema de archivos se convierten en el cuello de botella dominante.
- Además, el overhead de sincronización y asignación de memoria contribuye a que el speedup no sea ideal.

### Posibles mejoras

1. **Optimización I/O-bound:**  
- **Por qué:** El programa es parcialmente I/O-bound; el *System Time* crece al aumentar mucho el número de hilos.  
- **Cómo:** Usar formatos binarios más rápidos de parsear, como Parquet o Arrow, para reducir el tiempo de lectura y parsing de archivos grandes.

2. **Paralelismo eficiente y adaptativo:**  
- **Por qué:** El aprovechamiento del paralelismo no escala linealmente debido al overhead de sincronización y limitaciones de I/O.  
- **Cómo:** Ajustar dinámicamente el número de hilos según la carga de CPU e I/O. Superponer lectura y procesamiento en distintos pools de threads.  
Implementar un patrón **productor–consumidor (pipeline)**, donde un hilo lector produce chunks y los hilos trabajadores los consumen en paralelo, solapando lectura con cómputo y reduciendo tiempos de espera.

3. **Uso de estructuras de datos más eficientes:**  
- **Por qué:** Cada hilo mantiene sus propios HashMap y HashSet, haciendo que la memoria crezca casi linealmente con el número de hilos.  
- **Cómo:** Utilizar estructuras más compactas o específicas, como **FxHashMap** de `rustc_hash`, más rápida y ligera.  
Representar los destinos como índices enteros en lugar de strings, reduciendo uso de memoria y acelerando búsquedas.