## app.rs

app-subtitulo = Desarrollo de producto
app-inicio = Inicio
app-abra_um_projeto = Abra un proyecto en Inicio.
app-grupo_requisitos = Requisitos
app-requisitos = Requisitos
app-rastreabilidade = Trazabilidad
app-mudancas = Solicitudes de cambio
app-qfd = Casa de la calidad
app-grupo_fases = Fases
app-fases = Fases y compuertas
app-grupo_produto = Producto
app-estrutura = Estructura
app-variantes = Variantes
app-roteiros = Rutas
app-caracteristicas = Características
app-grupo_simulacao = Simulación
app-simulacao = Para la simulación
app-fase_atual = Fase: { $fase }
app-nao_abriu = No se pudo abrir { $pasta }: { $erro }
app-revisao_n = revisión { $n }
app-revisao_gravada = Revisión { $n } guardada.
app-gravar_revisao = Guardar revisión
app-gravar_revisao_ajuda = Guarda una copia del proyecto tal como está ahora, que nunca cambia (en la carpeta revisoes). Atajo: Ctrl+R.

## abertura

ab-abrir = Abrir proyecto
ab-abrir_ajuda = Elija la carpeta de un proyecto de producto que ya existe.
ab-novo = Nuevo proyecto
ab-novo_ajuda = Empiece un proyecto en blanco. Guarda cuando quiera.
ab-continuar = Continuar
ab-continuar_ajuda = Vuelva a lo que está abierto.
ab-nada_aberto_ainda = Ningún proyecto abierto todavía.
ab-precisa_nome = Escriba su nombre antes.
ab-recentes = Proyectos y estudios recientes
ab-onde_explicacao = Un proyecto es una carpeta con el archivo produto.json, las revisiones y el diario; puede estar en Google Drive para que el equipo vea el mismo proyecto. El estudio de una herramienta es un solo archivo.
ab-seu_nome = Su nombre:
ab-escolha_pasta = Elija la carpeta del proyecto
ab-nome_do_produto = Nombre del producto
ab-pasta = Carpeta
ab-sera_criada = Se creará la carpeta: { $pasta }
ab-criar = Crear
ab-o_que_fazer = ¿Qué quiere hacer?
ab-onde_salvo = Dónde se guarda
ab-nada_aberto = Nada abierto todavía.
ab-nada_aberto_texto = Lo que abra o cree aparece aquí, para volver con un clic.
ab-aberto_agora = Abierto ahora:
ab-mostrar_no_explorador = Mostrar en el explorador
ab-abrir_recente = Abrir
ab-nao_encontrada = no encontrada
ab-tirar_da_lista = Quitar de la lista
ab-procurar = Buscar…
ab-procurar_ajuda = Abre el explorador de archivos para elegir.
ab-dica_pasta = carpeta: escríbala o haga clic en Buscar…
ab-dica_arquivo = archivo: escríbalo o haga clic en Buscar…
ab-todos_os_arquivos = Todos los archivos

## fases padrão

fase-ideia = Idea
fase-ideia_objetivo = Oportunidad y alcance
fase-ideia_c1 = Problema u oportunidad descritos
fase-ideia_c2 = Cliente objetivo definido
fase-conceito = Concepto
fase-conceito_objetivo = Requisitos y concepto elegido
fase-conceito_c1 = Requisitos del cliente aprobados
fase-conceito_c2 = Concepto elegido
fase-projeto = Diseño
fase-projeto_objetivo = Estructura, especificaciones y proceso
fase-projeto_c1 = Estructura del producto completa
fase-projeto_c2 = Rutas definidas
fase-validacao = Validación
fase-validacao_objetivo = Prototipo, pruebas y proceso validados
fase-validacao_c1 = Verificaciones aprobadas
fase-validacao_c2 = Capacidad del proceso comprobada
fase-lancamento = Lanzamiento
fase-lancamento_objetivo = Producción y mercado
fase-lancamento_c1 = Plan de control liberado
fase-lancamento_c2 = Producción piloto concluida

## listas

tipo-cliente = Cliente
tipo-tecnico = Técnico
tipo-regulatorio = Regulatorio
tipo-seguranca = Seguridad
tipo-qualidade = Calidad
prio-deve = Debe tener
prio-deveria = Debería tener
prio-poderia = Podría tener
prio-nao_agora = No ahora
estado-rascunho = borrador
estado-proposto = propuesto
estado-aprovado = aprobado
estado-implementado = implementado
estado-verificado = verificado
estado-rejeitado = rechazado
metodo-teste = Prueba
metodo-inspecao = Inspección
metodo-analise = Análisis
metodo-demonstracao = Demostración
resultado-pendente = pendiente
resultado-passou = aprobó
resultado-falhou = falló
pedido-aberto = abierta
pedido-aprovado = aprobada
pedido-rejeitado = rechazada
decisao-seguir = Seguir
decisao-segurar = Retener
decisao-voltar = Volver
decisao-parar = Detener
item-produto = Producto
item-montagem = Ensamble
item-peca = Pieza
item-materia_prima = Materia prima
item-comprado = Comprado
classe-critica = Crítica
classe-maior = Mayor
classe-menor = Menor
dist-constante = Constante
dist-uniforme = Uniforme
dist-triangular = Triangular
dist-normal = Normal
dist-exponencial = Exponencial
dist-lognormal = Lognormal
dist-outra = Otra
dist-min = mín
dist-max = máx
dist-moda = moda
dist-media = media
dist-desvio = desvío

## requisitos.rs

req-titulo = Requisitos
req-explicacao = Lo que el producto debe cumplir. Empiece por lo que quiere el cliente; un requisito técnico nuevo entra debajo del elegido.
req-novo_dica = título del requisito nuevo
req-adicionar = Añadir
req-filtro = Mostrar:
req-todos = Todos
req-vazio = Ningún requisito todavía. Elija el tipo, escriba el título y haga clic en Añadir.
req-escolha = Elija un requisito de la lista.
req-congelado = Aprobado: el texto solo cambia mediante una solicitud de cambio.
req-campo_titulo = Título
req-campo_tipo = Tipo
req-campo_prioridade = Prioridad
req-campo_pai = Debajo de
req-sem_pai = (arriba de todo)
req-campo_fonte = Fuente
req-campo_texto = Descripción
req-campo_criterio = Criterio de aceptación
req-campo_estado = Estado
req-excluir = Eliminar requisito
req-especificacoes = Especificaciones
req-spec_descricao = Descripción
req-spec_alvo = Objetivo
req-spec_lie = LIE
req-spec_lse = LSE
req-spec_unidade = Unidad
req-spec_caracteristica = Característica
req-nova_spec = Nueva especificación
req-verificacoes = Verificaciones
req-ver_descricao = Descripción
req-ver_spec = Verifica
req-ver_todo = todo el requisito
req-ver_data = Fecha
req-ver_responsavel = Responsable
req-nova_verif = Nueva verificación
req-historico = Historial
req-sem_historico = Ningún cambio registrado.
req-resumo_dica = qué cambió
req-registrar = Registrar cambio
req-registrado = Cambio registrado: versión { $versao }.

## pedidos de mudança

pm-titulo = Solicitudes de cambio
pm-explicacao = Un requisito aprobado solo cambia mediante una solicitud aprobada. Aprobar sube la versión de los requisitos marcados y devuelve cada uno a propuesto.
pm-novo_dica = título de la solicitud
pm-abrir = Abrir solicitud
pm-vazio = Ninguna solicitud de cambio.
pm-aberto_por = Abierta por { $autor } el { $data }
pm-motivo = Motivo
pm-impacto = Impacto (costo, plazo, proceso, proveedores)
pm-requisitos = Requisitos afectados
pm-aprovar = Aprobar
pm-rejeitar = Rechazar
pm-decidido = Decidido por { $quem } el { $data }
pm-decisao_registrada = Decisión registrada.

## rastreabilidade

ras-titulo = Trazabilidad
ras-explicacao = Requisito → especificación → verificación. Haga clic en un requisito para editarlo.
ras-cobertura = Verificados: { $pct } %
ras-sem_spec = Sin especificación: { $n }
ras-sem_verif = Especificaciones sin verificación: { $n }
ras-com_falha = Con falla: { $n }
ras-requisito = Requisito
ras-estado = Estado
ras-especificacao = Especificación
ras-verificacao = Verificación
ras-falta_spec = falta especificar
ras-falta_verif = falta verificar

## qfd.rs

qfd-titulo = Casa de la calidad (QFD)
qfd-explicacao = Lo que el cliente quiere (filas) frente a cómo lo cumple el producto (columnas). Haga clic en el dibujo para editar: en las celdas, el techo, las flechas, el peso y la evaluación.
qfd-nova_necessidade = Necesidad
qfd-nova_tecnica = Característica técnica
qfd-trazer_requisitos = Traer requisitos del cliente
qfd-trazer_ajuda = Crea una fila por cada requisito del cliente que aún no está en la casa.
qfd-exemplo = Ver un ejemplo
qfd-vazio_titulo = Arme la casa de la calidad
qfd-vazio_texto = Empiece por las necesidades del cliente, o traiga los requisitos del cliente que ya escribió. Después, las características técnicas que las cumplen.
qfd-nosso_produto = Nuestro producto
qfd-avaliando = Evaluando:
qfd-meta = Meta
qfd-concorrente_dica = competidor
qfd-novo_concorrente = Añadir competidor
qfd-correlacoes = Correlaciones
qfd-correlacao_entre = { $a } × { $b }: haga clic para cambiar (++, +, −, −−, ninguna)
qfd-sentido_ajuda = Sentido de mejora: haga clic para cambiar (aumentar, en el objetivo, disminuir).
qfd-sem_nome = (sin nombre)
qfd-solta = Ninguna necesidad ligada a esta característica.
qfd-clique_editar = Haga clic para editar; arrastre para cambiar el orden.
qfd-avaliacao = Evaluación competitiva
qfd-peso_ajuda = Peso de 1 a 5: el clic suma, el botón derecho resta.
qfd-necessidade = Necesidad del cliente
qfd-necessidade_dica = necesidad
qfd-peso = Peso
qfd-tecnica = Característica técnica
qfd-tecnica_dica = característica
qfd-unidade = Unidad
qfd-alvo = Objetivo
qfd-importancia = Importancia
qfd-importancia_relativa = Importancia relativa
qfd-ordem = Orden
qfd-dificuldade = Dificultad
qfd-dificuldade_ajuda = Dificultad técnica de 0 a 5: haga clic para cambiar.
qfd-fraca = Ninguna característica técnica cumple bien esta necesidad.
qfd-dica_editar = Haga clic en una necesidad o en una característica técnica para editar el texto, el objetivo y la dificultad.
qfd-tirar = Quitar
qfd-concorrentes = Productos evaluados:
qfd-forte = fuerte (9)
qfd-media = media (3)
qfd-fraca_rel = débil (1)
qfd-aumentar = aumentar
qfd-no_alvo = en el objetivo
qfd-diminuir = disminuir
qfd-dica_cliques = El clic cambia el símbolo; el botón derecho en una celda la limpia. En la evaluación, haga clic en la nota de quien esté elegido en "Evaluando".
qfd-celula = { $nec } × { $tec }: { $forca } · peso { $peso } → { $pontos }
qfd-ex_n1 = Liviano para cargar
qfd-ex_n2 = Resistente a caídas
qfd-ex_n3 = Cómodo de sostener
qfd-ex_n4 = Precio accesible
qfd-ex_t1 = Masa
qfd-ex_t2 = Espesor de la pared
qfd-ex_t3 = Radio del agarre
qfd-ex_t4 = Costo de material
qfd-ex_concorrente = Competidor A

## fases.rs

fas-titulo = Fases y compuertas
fas-explicacao = Cada fase termina en una compuerta. Con las entregas hechas, la lista de verificación completa y los aprobadores de acuerdo, la compuerta decide: seguir, retener, volver o detener.
fas-concluida = concluida
fas-em_andamento = en curso
fas-a_fazer = por hacer
fas-nova_fase = Nueva fase
fas-fase_n = Fase { $n }
fas-projeto_concluido = Proyecto concluido.
fas-projeto_parado = Proyecto detenido.
fas-fase_titulo = Fase { $n }: { $nome }
fas-nome = Nombre
fas-objetivo = Objetivo
fas-inicio = Inicio previsto
fas-fim = Fin previsto
fas-entregas = Entregas
fas-entrega_dica = entrega
fas-responsavel = responsable
fas-documento = dónde está
fas-nova_entrega = Nueva entrega
fas-checklist = Lista de verificación
fas-novo_item = Nuevo ítem
fas-aprovadores = Aprobadores
fas-aprovador_dica = nombre o área
fas-aprovou = aprobó
fas-novo_aprovador = Nuevo aprobador
fas-remover_fase = Eliminar fase
fas-portao = Compuerta
fas-sem_pendencias = Sin pendientes: puede seguir.
fas-pendencias = { $n ->
    [one] Falta 1 cosa:
   *[other] Faltan { $n } cosas:
}
fas-pend_entrega = entrega: { $nome }
fas-pend_checklist = lista de verificación: { $nome }
fas-pend_aprovador = aprobación: { $nome }
fas-justificativa = justificación
fas-seguir_bloqueado = Resuelva los pendientes de la compuerta antes de seguir.
fas-decisao_registrada = Decisión de la compuerta registrada.
fas-linha_do_tempo = Línea de tiempo
fas-sem_decisoes = Ninguna decisión de compuerta todavía.

## estrutura.rs

est-titulo = Estructura del producto
est-explicacao = Los ítems y la lista de materiales en varios niveles. Un ítem nuevo entra como componente del ítem elegido.
est-novo_dica = nombre del ítem nuevo
est-adicionar = Añadir ítem
est-escolha = Elija un ítem de la lista.
est-codigo = Código
est-nome = Nombre
est-tipo = Tipo
est-unidade = Unidad
est-cor = Color en 3D
est-componentes = Componentes (por unidad)
est-escolha_componente = elija el componente
est-por_componente = Añadir componente
est-excluir = Eliminar ítem
est-explosao = Explosión (cantidad por unidad de producto)

## variantes

var-titulo = Variantes
var-explicacao = El mismo producto con opciones: componentes cambiados, quitados o adicionales. La demanda dice cuánto de cada una entra en la simulación.
var-nova_dica = nombre de la variante
var-adicionar = Añadir variante
var-sem_produto = Cree antes un ítem de tipo producto en la Estructura.
var-vazio = Ninguna variante: la simulación usa cada producto tal como está. Una variante es el mismo producto con un componente cambiado, quitado o de más.
var-nome = Nombre
var-produto = Producto
var-demanda = Demanda
var-pct = { $pct } % de la demanda
var-trocas = Cambios
var-tirar = (quitar)
var-nova_troca = Nuevo cambio
var-novo_extra = Componente adicional
var-excluir = Eliminar variante

## roteiros.rs

rot-titulo = Rutas
rot-explicacao = Las operaciones de cada ítem, en orden. El recurso se vuelve un procesador en el modelo de UTSim; los recursos con el mismo nombre son el mismo puesto.
rot-sem_itens = Una ruta es de un ítem del producto. Cree el primero aquí y póngale nombre; los demás ítems están en la Estructura.
rot-item = Ítem:
rot-nova_operacao = Nueva operación
rot-operacao_n = Operación { $n }
rot-vazio = Este ítem aún no tiene operaciones. Cada operación tiene un recurso (puesto o máquina) y un tiempo.
rot-sequencia = Secuencia
rot-nome = Nombre
rot-recurso = Recurso
rot-recurso_dica = puesto o máquina
rot-capacidade = Capacidad
rot-tempo = Tiempo de proceso
rot-setup = Setup
rot-tempos_variante = Tiempos propios por variante
rot-excluir = Eliminar operación

## características

car-titulo = Características críticas
car-explicacao = Medidas del producto con límites. Si se ligan a una operación, van al nodo en el modelo y Calidad las lee de allí.
car-nova = Nueva característica
car-vazio = Ninguna característica todavía. Una característica es una medida del producto con límites, como una longitud de 500 ± 2 mm.
car-nome = Nombre
car-nominal = Nominal
car-lie = LIE
car-lse = LSE
car-unidade = Unidad
car-classe = Clase
car-item = Ítem
car-operacao = Operación
car-desvio = Desvío
car-desvio_ajuda = La desviación estándar esperada del proceso. Cero: un octavo de la tolerancia (Cp 1,33).
car-problema = { $nome }: { $problema }
car-prob_sem_nome = sin nombre
car-prob_limites = el LIE debe ser menor que el LSE
car-prob_nominal = el nominal está fuera de los límites

## simulacao.rs

sim-titulo = Para la simulación
sim-explicacao = Las rutas se convierten en una línea: una cola por puesto, un tipo de ítem por variante y las características en los nodos. Cada variante sigue su ruta, con las estaciones en paralelo, el retrabajo y el desecho. Simule aquí mismo, o genere el modelo para abrirlo en UTSim.
sim-linha = La línea
sim-recurso = Recurso
sim-capacidade = Capacidad
sim-tempo_de = Tiempo medio: { $nome }
sim-mistura = La llegada mezcla las variantes por la demanda. Cada variante sigue su ruta: no entra en la cola de un recurso por el que no pasa.
sim-corrida = La corrida
sim-intervalo = Intervalo medio entre llegadas
sim-duracao = Duración
sim-aquecimento = Calentamiento
sim-replicacoes = Réplicas
sim-unidade_tempo = Intervalo, duración y calentamiento van en la misma unidad de tiempo de las rutas. El modelo no fija la unidad: elija una (segundos, por ejemplo) y úsela en todo.
sim-gerar_titulo = Generar un modelo nuevo
sim-gerar = Generar modelo
sim-gerar_ajuda = Guarda un archivo .ron que UTSim abre (reemplaza el archivo si ya existe).
sim-gerado = Modelo guardado en { $arquivo }.
sim-atualizar_titulo = Actualizar un modelo que ya existe
sim-atualizar_explicacao = Guarda los tiempos, las capacidades, los setups y las características en los procesadores del mismo nombre. La distribución y el resto del modelo quedan como están.
sim-atualizar = Actualizar modelo
sim-atualizado = Modelo actualizado: { $arquivo }.
sim-avisos = Avisos
sim-filtro_ron = Modelo de UTSim (.ron)

## atalhos, exemplo e estados vazios

app-atalhos = Atajos
app-atalhos_ajuda = Ctrl+S guarda. Ctrl+Shift+S guarda como. Ctrl+R guarda una revisión. Ctrl+Z deshace; Ctrl+Y o Ctrl+Shift+Z rehace. Ctrl+1 a Ctrl+9 cambian de pantalla, en el orden de la barra.
app-gravado_agora = Guardado.
app-carregar_exemplo = Cargar el ejemplo de la bicicleta
ab-fases = Fases
req-vazio_titulo = Escriba el primer requisito
req-vazio_texto = Empiece por lo que quiere el cliente. Después, desglose en requisitos técnicos, regulatorios, de seguridad y de calidad, cada uno debajo del que lo originó.
req-primeiro = Primer requisito
req-novo_titulo = Nuevo requisito
req-soltar_topo = Suelte aquí para llevar arriba de todo
req-dica_arrastar = Arrastre sobre otro requisito para ponerlo debajo de él. Con Shift, queda justo antes, en el mismo nivel.
req-movido = Requisito movido.
pm-vazio_titulo = Ninguna solicitud de cambio
est-vazio_titulo = Arme la estructura del producto
est-vazio_texto = Cree el producto y los ítems que lo componen: ensambles, piezas, materias primas y comprados. Arrastre un ítem sobre otro para ponerlo como componente.
est-primeiro_produto = Crear el producto
est-novo_produto = Nuevo producto
est-soltar_aqui = Suelte aquí para poner como componente
est-dica_arrastar = Arrastre sobre otro ítem para ponerlo como componente suyo.
est-posto_em = { $item } entró en { $pai }.
var-vazio_titulo = Sin variantes
rot-vazio_titulo = Sin operaciones
rot-sem_itens_titulo = Sin ítems
car-vazio_titulo = Sin características
fas-vazio_titulo = Elija las fases del proyecto
fas-vazio_texto = Use el modelo estándar (Idea, Concepto, Diseño, Validación, Lanzamiento), el APQP, o arme el suyo fase a fase.
fas-usar_padrao = Modelo estándar
fas-usar_apqp = Modelo APQP
fas-apqp_ajuda = Las cinco fases de la planificación avanzada de la calidad del producto, con la lista de verificación de cada una.
fas-trocar_modelo = Cambiar el modelo:
fas-dica_arrastar = Arrastre una fase que aún no empezó para cambiar el orden.

## modelo APQP

apqp-1 = Planificar y definir
apqp-1_objetivo = Voz del cliente, metas y plan del programa
apqp-1_c1 = Metas de diseño y de confiabilidad definidas
apqp-1_c2 = Lista preliminar de características especiales
apqp-1_c3 = Plan y cronograma del programa aprobados
apqp-2 = Diseño del producto
apqp-2_objetivo = Dibujo, especificaciones y verificación del diseño
apqp-2_c1 = AMEF de diseño hecho
apqp-2_c2 = Dibujos y especificaciones liberados
apqp-2_c3 = Verificación del diseño concluida
apqp-3 = Diseño del proceso
apqp-3_objetivo = Flujo del proceso, distribución en planta y plan de control de prelanzamiento
apqp-3_c1 = Diagrama de flujo del proceso listo
apqp-3_c2 = AMEF de proceso hecho
apqp-3_c3 = Plan de control de prelanzamiento
apqp-4 = Validación del producto y del proceso
apqp-4_objetivo = Lote piloto, capacidad y aprobación de la pieza
apqp-4_c1 = Lote piloto producido
apqp-4_c2 = Estudio de capacidad y de medición aprobados
apqp-4_c3 = Aprobación de la pieza de producción
apqp-5 = Retroalimentación y mejora
apqp-5_objetivo = Menos variación, cliente satisfecho, lecciones aprendidas
apqp-5_c1 = Plan de control de producción en uso
apqp-5_c2 = Lecciones aprendidas registradas

## exemplo da bicicleta

ex-bicicleta = Bicicleta urbana
ex-quadro = Cuadro
ex-roda26 = Rueda rodado 26
ex-roda29 = Rueda rodado 29
ex-raio = Rayo
ex-tubo = Tubo de aluminio
ex-aro26 = Aro 26
ex-aro29 = Aro 29
ex-op_corte = Cortar tubos
ex-op_solda = Soldar cuadro
ex-op_raiar = Enrayar rueda
ex-op_montar = Montaje final
ex-rec_serra = Sierra
ex-rec_solda = Soldadura
ex-rec_rodas = Ruedas
ex-rec_montagem = Montaje
ex-car_comprimento = Longitud del cuadro
ex-car_solda = Cordón de soldadura
ex-req_leve = Liviana para cargar al hombro
ex-req_massa = Masa total de hasta 12 kg
ex-req_freio = Frenar con seguridad bajo la lluvia
ex-req_norma = Cumplir la norma de bicicletas
ex-req_quadro = Cuadro dentro de la tolerancia
ex-fonte_cliente = Encuesta a ciclistas urbanos
ex-criterio_leve = 8 de cada 10 personas la levantan sin esfuerzo
ex-spec_massa = Masa de la bicicleta armada
ex-spec_freio = Distancia de frenado a 25 km/h, pista mojada
ex-ver_balanca = Pesaje en balanza calibrada
ex-ver_pista = Ensayo en pista mojada
ex-entrega_pesquisa = Estudio de mercado
ex-entrega_caso = Caso de negocio
ex-diretoria = Dirección
sim-chegada = Llegada
sim-a_cada = cada { $t }
sim-saida = Salida
sim-carga = carga { $pct } %
sim-gargalo = cuello de botella
sim-carga_ajuda = La carga se estima con el promedio de los tiempos, ponderado por la demanda, sobre la capacidad y el intervalo entre llegadas. Por encima de 100 %, la cola crece sin parar; la simulación muestra la variación.

## rodada de acabamento

est-arraste_para_ca = Arrastre aquí un elemento de la lista
qfd-conflito = { $a } y { $b } tiran en sentidos opuestos: mejorar una empeora la otra.
qfd-legenda_titulo = Símbolos
req-cancelar = Cancelar
req-confirmar_excluir = ¿Eliminar este requisito? Sus hijos suben al nivel superior.
req-contagem = { $spec } espec. · { $ok }/{ $ver } verif.
req-contagem_ajuda = Especificaciones, y verificaciones aprobadas del total.
req-excluir_ajuda = Pide confirmación antes de eliminar.
req-sec_identificacao = Identificación
req-sem_spec = Aún no hay especificaciones. Exprese el requisito en números: objetivo, límites y unidad.
req-sem_verif = Aún no hay verificaciones. Indique cómo se demostrará este requisito: ensayo, inspección, análisis o demostración.
req-spec_descricao_dica = qué se mide
req-spec_vazio_ajuda = Objetivo, LIE y LSE: deje vacío lo que no aplica.

## integração e datas

data-dica = AAAA-MM-DD
data-invalida = Fecha no válida. Use AAAA-MM-DD (o DD/MM/AAAA).
data-antes = Esta fecha es anterior a {"{"}limite{"}"}.
est-sec_identificacao = Identificación
est-confirmar_excluir = ¿Eliminar este elemento? También sale de las listas, las variantes y las rutas.
int-no_aberto = Abierto desde el nodo { $no } del simulador: la ruta del elemento que pasa por él.
int-no_sem_roteiro = Ninguna ruta de este proyecto pasa por el recurso { $no }.
int-sem_qualidade = UTSim Qualidade no está instalado en este equipo: instálelo desde el launcher de UTSim.
int-qualidade = Calidad
int-qualidade_ajuda = Abre UTSim Qualidade en el nodo de esta operación, en el último modelo generado o actualizado. Al cerrarlo, el estudio de capacidad vuelve con el Cpk.
int-qualidade_sem_operacao = Elija antes la operación donde se mide la característica.
int-qualidade_sem_modelo = Genere o actualice antes el modelo en la pantalla Para la simulación.
int-qualidade_aberta = UTSim Qualidade abierto en el nodo { $no }.

## diário, assinaturas e modelo ligado

app-grupo_equipe = Equipo
app-diario = Diario
dia-chegou = Llegaron cambios de otras personas.
dia-titulo = Diario
dia-explicacao = Varias personas pueden editar este proyecto al mismo tiempo, cada una en su computadora, con la carpeta en Google Drive. Cada grabación se vuelve un archivo nuevo, firmado con la clave de quien grabó; la aplicación junta las grabaciones de todos cada pocos segundos. Cambios en el mismo campo: vale el más reciente.
dia-confere = Todo cuadra
dia-resumo = { $lotes } grabaciones de { $pessoas } personas, todas con la firma de quien grabó. { $selos } firmas de compuerta.
dia-problemas = Algo no cuadra
dia-selos_ruins = { $n ->
    [one] Una firma de compuerta no cuadra (el archivo fue modificado).
   *[other] { $n } firmas de compuerta no cuadran (los archivos fueron modificados).
}
dia-problemas_ajuda = Una grabación que no cuadra queda fuera del proyecto. Esto revela un cambio hecho fuera de la aplicación, pero no lo impide, y no es una firma con validez legal.
dia-pendentes = { $n ->
    [one] Un archivo aún está llegando por la sincronización.
   *[other] { $n } archivos aún están llegando por la sincronización.
}
dia-pessoas = Personas
dia-ninguem = Nadie grabó todavía.
dia-voce = usted
dia-n_lotes = { $n ->
    [one] 1 grabación
   *[other] { $n } grabaciones
}
dia-ultima = última el { $quando }
dia-n_selos = { $n ->
    [one] 1 firma de compuerta
   *[other] { $n } firmas de compuerta
}
dia-sua_chave = Su clave en esta computadora empieza con { $chave }. Queda en su perfil, nunca en la carpeta del proyecto.
dia-linha = Grabaciones
dia-sem_lotes = Ninguna grabación todavía: el primer cambio crea una.
dia-n_ops = { $n ->
    [one] 1 cambio
   *[other] { $n } cambios
}
dia-mais_antigos = y { $n } grabaciones más antiguas.
dia-area_revisao = Revisión
dia-area_projeto = Proyecto
dia-prob_hash = Una grabación de { $pessoa } fue modificada después de grabada y quedó fuera.
dia-prob_assinatura = Una grabación de { $pessoa } tiene una firma que no cuadra y quedó fuera.
dia-prob_autor = Una grabación a nombre de { $pessoa } fue firmada por otra clave y quedó fuera.
dia-prob_corpo = Un archivo en la carpeta de { $pessoa } no es una grabación de la aplicación y quedó fuera.
dia-prob_falta = Faltan grabaciones de { $pessoa } después de la { $n } (¿la carpeta aún se está sincronizando?).
dia-prob_ordem = La grabación { $n } de { $pessoa } no apunta a la anterior.
dia-prob_bifurcacao = { $pessoa } tiene dos grabaciones { $n } diferentes (¿una copia de seguridad restaurada?).
fas-assinar = Firmar
fas-assinar_ajuda = Sella su aprobación con la clave de esta computadora. Si la fase cambia después, la firma avisa.
fas-assinada_ok = Firma grabada.
fas-assinada = firmada
fas-assinada_mudou = cambió después
fas-assinatura_invalida = no cuadra
fas-assinada_ajuda = Firmada por { $quem }, clave { $chave }.
sim-ligado = Modelo vinculado: { $arquivo }
sim-ligado_em_dia = Modelo vinculado y al día: { $arquivo }
sim-ligado_pilula = vinculado
sim-para_tras_pilula = atrasado
sim-para_tras = El modelo { $arquivo } quedó atrasado: la estructura, las rutas o las características cambiaron después de grabarlo.
sim-atualizar_ligado = Actualizar el modelo vinculado
sim-atualizar_ligado_ajuda = Graba los tiempos, las capacidades, los setups y las características en el modelo, sin tocar el diseño.
sim-ligado_sumiu = El archivo del modelo ya no está. Genere uno nuevo abajo.

## capacidade que volta da Qualidade

car-cpk = Cpk
car-cpk_aguardando = esperando…
car-cpk_aguardando_ajuda = UTSim Qualidade está abierto en el nodo de esta característica. Haga allí el estudio de capacidad y cierre la aplicación: el Cpk vuelve aquí.
car-cpk_ajuda = Aún sin estudio de capacidad. El botón Calidad abre UTSim Qualidade en el nodo; al cerrarlo, el Cp y el Cpk vuelven aquí.
car-cpk_historico = Estudios de capacidad (el más nuevo primero):
car-cpk_chegou = La capacidad de { $nome } volvió de Qualidade: Cpk { $cpk }.
car-cpk_sem_estudo = Qualidade se cerró sin un estudio de capacidad de { $nome }.
car-cpk_erro = Qualidade no hizo el estudio de { $nome }: { $erro }
car-cpk_outras = { $n ->
    [one] Una característica más recibió su Cpk.
   *[other] { $n } características más recibieron su Cpk.
}

## avisos e erros da exportação (utsim_produto_core::simulacao::Mensagem)
exp-sem_produto = No hay producto para simular: cree un ítem de tipo producto o una variante.
exp-sem_recursos = Ninguna operación tiene recurso: defina las rutas antes de simular.
exp-fora_de_ordem = { $fluxo }: pasa por { $recurso } fuera del orden de la línea; la línea sigue el orden del primer producto.
exp-operacao_sem_recurso = { $fluxo }: la operación { $operacao } no tiene recurso y queda fuera.
exp-passa_duas_vezes = { $fluxo }: pasa dos veces por { $recurso }; solo cuenta la primera operación.
exp-tempo_invalido = { $recurso }: tiempo no válido ({ $erro }).
exp-caracteristica_repetida = { $recurso }: la característica { $nome } aparece dos veces; solo entra la primera.
exp-intervalo_zero = El intervalo entre llegadas debe ser mayor que cero.
exp-demanda_zero = La demanda de las variantes suma cero.
exp-recurso_reservado = Un recurso no puede llamarse { $recurso }: cambie el nombre en la ruta.
exp-tipo_novo = Tipo de ítem nuevo en el modelo: { $tipo }.
exp-sem_processador = El modelo no tiene el procesador { $recurso }.
exp-nao_e_processador = { $recurso } existe en el modelo, pero no es un procesador.

## relatório do portão (relatorio.rs)
rel-botao = Informe de la puerta
rel-botao_ajuda = Guarda el informe de esta fase (HTML y PDF) en la carpeta relatorios del proyecto.
rel-gravado = Informe guardado en { $arquivo } (con el PDF al lado).
rel-titulo = Puerta: { $fase }
rel-revisao = Revisión { $n }
rel-fase = Fase
rel-projeto = Proyecto
rel-situacao = Situación
rel-nenhuma = Ninguna.
rel-entrega = Entregable
rel-responsavel = Responsable
rel-onde = Dónde está
rel-feita = Hecha
rel-item = Ítem
rel-ok = OK
rel-nome = Nombre
rel-data = Fecha
rel-assinatura = Firma
rel-decisoes = Decisiones de esta puerta
rel-decisao = Decisión
rel-quem = Quién
rel-sim = sí
rel-nao = no
rel-aviso_assinatura = La columna Firma muestra los sellos de la aplicación: revelan un cambio hecho fuera de ella, pero no son una firma digital con valor legal.
rel-rodape = Informe generado por UTSim Producto.
rot-tirar_caracteristica_aviso = Quita la característica y todo su historial de Cpk.
qfd-tirar_necessidade_aviso = Quita la necesidad y todas las relaciones de su fila.
qfd-tirar_tecnica_aviso = Quita la característica técnica y todas las relaciones de su columna.
qfd-tirar_concorrente_aviso = Quita el competidor y todas sus notas.
qfd-trazer_sem_requisitos = No hay requisitos del cliente en el proyecto para traer.
fas-trocar_modelo_aviso = Cambia todas las fases; se pierden entregables, checklist, aprobadores y fechas escritos.
fas-confirmar_decisao = ¿Registrar la decisión "{ $decisao }"? Va al diario y no se puede deshacer.
fas-confirmar = Confirmar
fas-cancelar = Cancelar

## excluir e desfazer (app.rs, widgets.rs)
app-desfazer = Deshacer
app-desfazer_ajuda = Deshace el último cambio en el proyecto (Ctrl+Z).
app-refazer = Rehacer
app-refazer_ajuda = Rehace lo que se deshizo (Ctrl+Y o Ctrl+Shift+Z).
app-desfeito = Cambio deshecho. Ctrl+Y lo rehace.
app-refeito = Cambio rehecho.
req-excluido = Requisito { $codigo } eliminado. Ctrl+Z lo deshace.
est-excluido = { $nome } eliminado. Ctrl+Z lo deshace.

## regras do projeto (utsim_produto_core::Erro::Aviso), reabrir, remover fase e pedido
err-quantidade_zero = La cantidad debe ser mayor que cero.
err-item_nao_existe = El ítem #{ $id } no existe.
err-item_ciclo = El ítem quedaría dentro de sí mismo.
err-componente_fora = El componente no está en ese ítem.
err-requisito_ciclo = El requisito quedaría debajo de sí mismo.
err-requisito_nao_existe = El requisito #{ $id } no existe.
err-requisito_aprovado = { $codigo } ya está aprobado: el cambio necesita una solicitud de cambio aprobada.
err-pedido_nao_existe = La solicitud #{ $id } no existe.
err-pedido_decidido = { $codigo } ya fue decidida.
err-pedido_usado = { $codigo } fue aprobada y está en el historial de los requisitos: queda como registro.
err-projeto_encerrado = El proyecto está cerrado. Reábralo para decidir de nuevo.
err-projeto_aberto = El proyecto no está cerrado.
err-sem_fases = No hay fases.
err-portao_pendencias = La compuerta tiene { $n } pendiente(s).
err-primeira_fase = Ya está en la primera fase.
err-fase_fora = Esa fase no está en la lista.
err-fase_comecou = Solo las fases que aún no empezaron cambian de lugar o se quitan.
err-fase_com_decisao = La fase tiene decisiones registradas y queda como registro.
decisao-reabrir = Reabrir
fas-reabrir = Reabrir el proyecto
fas-reabrir_aviso = Vuelve a la fase en que estaba el proyecto, y la reapertura entra en la línea de tiempo.
fas-reaberto = Proyecto reabierto.
fas-removida = Fase { $nome } quitada.
pm-excluir = Eliminar solicitud
pm-excluir_aviso = Borra la solicitud. Una solicitud aprobada no sale, porque está en el historial de los requisitos.
pm-excluido = Solicitud { $codigo } eliminada.

## visão geral, salvar e os campos por tipo de requisito
app-visao = Visión general
app-nao_salvou = No se pudo guardar en { $pasta }: { $erro }
app-salvo_em = Guardado en { $pasta }. De aquí en adelante el proyecto se guarda solo.
app-salvar_ajuda = Guarda el proyecto (Ctrl+S). La primera vez pregunta el nombre y la carpeta.
app-salvar_como_ajuda = Guarda una copia en otra carpeta y sigue en ella (Ctrl+Shift+S).
ab-salvar_projeto = Guardar el proyecto
dia-sem_pasta_titulo = El diario empieza cuando se guarda el proyecto
dia-sem_pasta_texto = Una vez guardado en una carpeta, cada cambio queda registrado aquí, con quién lo hizo y cuándo.
sim-falta_titulo = Todavía no se puede simular
pm-requisitos_ajuda = Una solicitud de cambio sirve para cambiar requisitos que ya fueron aprobados. Solo ellos aparecen aquí.
pm-sem_aprovados = Ningún requisito aprobado todavía. Mientras un requisito no esté aprobado, cámbielo directamente en la pantalla Requisitos.
vis-titulo = Visión general
vis-explicacao = Los pasos para armar el proyecto, en orden. Empiece por donde quiera y guarde cuando quiera.
vis-nome_dica = ej.: Bicicleta urbana
vis-descricao = Descripción
vis-descricao_dica = para qué sirve el producto y para quién
vis-passos = Pasos del proyecto
vis-requisitos = Lo que el producto debe cumplir: lo que quiere el cliente, normas, seguridad y calidad.
vis-qfd = Une lo que quiere el cliente con las características técnicas y muestra lo que pesa más.
vis-estrutura = Las piezas y los conjuntos del producto, con la cantidad de cada uno.
vis-roteiros = Cómo se hace cada ítem: las operaciones, los recursos y los tiempos.
vis-caracteristicas = Las medidas que importan, con límites, y la operación donde nace cada una.
vis-simulacao = Simula la línea para probar la capacidad antes de producir, y genera el modelo para UTSim.
vis-fases = Divide el proyecto en fases y decide, en cada compuerta, si sigue.
vis-modelo_gerado = modelo generado
vis-abrir = Abrir
vis-comecar = Empezar
vis-quantos = { $n } hasta ahora
vis-vazio = aún vacío
vis-exemplo_ajuda = Llena el proyecto con un ejemplo completo, para conocer la aplicación sin escribir nada.
tipo-cliente_ajuda = Lo que quiere el cliente, con sus palabras. Todavía sin números.
tipo-tecnico_ajuda = Cómo el producto atiende un pedido, en términos de ingeniería. Suele tener número: objetivo y límites.
tipo-regulatorio_ajuda = Lo que exige una norma o una ley. Necesita evidencia de que se cumplió.
tipo-seguranca_ajuda = Lo que evita un peligro para quien usa o fabrica el producto.
tipo-qualidade_ajuda = Un nivel de calidad que el producto o el proceso debe mantener.
req-campo_titulo_ajuda = Una frase corta que dice el requisito.
req-campo_tipo_ajuda = Cliente: lo que quiere. Técnico: cómo el producto lo atiende. Regulatorio: lo que exige la norma. Seguridad: lo que evita un peligro. Calidad: un nivel a mantener.
req-campo_prioridade_ajuda = Debe tener: sin eso el producto no sirve. Debería tener: importante, pero se puede lanzar sin él. Podría tener: bueno si cabe. Ahora no: queda para una próxima versión.
req-campo_atende = Atiende a
req-campo_atende_ajuda = El requisito que este traduce a ingeniería. Normalmente es un pedido del cliente.
req-fonte_cliente = Quién lo pidió
req-fonte_cliente_ajuda = De dónde vino el pedido: un cliente, una encuesta, un reclamo, el área comercial.
req-fonte_cliente_dica = ej.: encuesta con 40 ciclistas
req-fonte_norma = Norma o ley
req-fonte_norma_ajuda = La norma o ley que lo exige, con el apartado.
req-fonte_norma_dica = ej.: ISO 4210, apartado 4.2
req-fonte_perigo = Peligro o norma
req-fonte_perigo_ajuda = El peligro que este requisito evita, o la norma de seguridad que lo exige.
req-fonte_perigo_dica = ej.: caída por rotura de la horquilla
req-campo_texto_ajuda = El requisito por extenso, con el contexto que necesitaría alguien de fuera.
req-campo_como_saber = Cómo saber que se cumplió
req-campo_como_saber_ajuda = Lo que tiene que pasar para que todos estén de acuerdo en que el requisito se cumplió.
req-campo_como_saber_dica = ej.: el ciclista levanta la bicicleta con una mano
req-campo_situacao = Situación
req-campo_situacao_ajuda = Borrador: todavía escribiéndose. Propuesto: listo para evaluar. Aprobado: queda bloqueado y solo cambia por solicitud de cambio. Implementado y verificado: ya está en el producto y fue probado. Rechazado: no se hará.
req-especificacoes_opcional = En números (opcional)
req-especificacoes_ajuda = Diga el requisito en número: el objetivo y los límites (LIE es el mínimo aceptado, LSE es el máximo). Deje vacío lo que no aplica.
req-verificacoes_ajuda = Cómo se probará este requisito: ensayo, inspección, análisis o demostración, y el resultado.
req-mais_detalhes = Más detalles
req-campo_pai_ajuda = El requisito de arriba en la jerarquía. Arriba del todo: no depende de otro.
req-campo_origem = Origen
req-campo_origem_ajuda = De dónde vino este requisito, si quiere registrarlo.
req-historico_ajuda = Cada cambio registrado sube la versión y guarda quién cambió, cuándo y qué.

## o caminho do portão, a ajuda dos campos e a operação com Excluir
decisao-seguir_ajuda = Pasa a la fase siguiente. Solo con la compuerta sin pendientes.
decisao-segurar_ajuda = Se queda en la fase y registra que la compuerta se evaluó y todavía falta algo.
decisao-voltar_ajuda = Vuelve a la fase anterior, para rehacer lo que no quedó bien.
decisao-parar_ajuda = Cierra el proyecto aquí. Se puede reabrir después.
decisao-reabrir_ajuda = Reabre el proyecto en la fase en que estaba.
fas-nome_ajuda = Cómo aparece la fase en la línea de fases y en los informes.
fas-objetivo_ajuda = Lo que debe estar resuelto cuando termine esta fase.
fas-passo_entregas = Qué entregar
fas-passo_entregas_ajuda = Los documentos, prototipos o informes que produce la fase. Marque cada uno cuando esté listo.
fas-passo_checklist = Qué comprobar
fas-passo_checklist_ajuda = Las preguntas que deben tener respuesta "sí" antes de seguir.
fas-passo_aprovadores = Quién aprueba
fas-passo_aprovadores_ajuda = Las personas o áreas que deben estar de acuerdo. Quien aprueba marca "aprobó" y puede firmar.
fas-passo_decidir = Decidir en la compuerta
fas-passo_decidir_ajuda = Con todo lo anterior listo, la compuerta habilita Seguir. Las otras salidas valen en cualquier momento.
fas-datas_ajuda = Las fechas previstas aparecen en la línea de fases. No bloquean nada.
fas-remover_fase_aviso = Quita la fase del proyecto, con sus entregas, su lista de comprobación y sus aprobadores.
fas-remover_fase_nao = Solo se puede eliminar una fase que aún no empezó y no tiene decisión registrada.
fas-justificativa_dica = por qué esta decisión (opcional)
fas-portao_passado = La compuerta de esta fase ya fue decidida. Las decisiones están en la línea de tiempo, abajo.
fas-portao_futuro = La compuerta de esta fase se abre cuando el proyecto llegue a ella.
est-nome_ajuda = Cómo aparece el ítem en las listas, en la explosión y en el modelo.
est-tipo_ajuda = Producto: lo que se vende. Ensamble: une otros ítems. Pieza: hecha aquí. Materia prima: lo que consume la pieza. Comprado: viene listo de fuera.
est-unidade_ajuda = En qué se cuenta el ítem: ud, kg, m…
est-codigo_ajuda = El código del ítem, único en el proyecto. La aplicación sugiere uno.
est-cor_ajuda = El color del ítem en la simulación 3D, como #rrggbb. Vacío: el color estándar.
rot-confirmar_excluir = ¿Eliminar esta operación? Las características ligadas a ella quedan sin operación.
rot-sequencia_ajuda = El orden de las operaciones del ítem: la menor va primero. Use de 10 en 10 para poder intercalar otra después.
rot-recurso_ajuda = El puesto o la máquina que hace la operación. Las operaciones con el mismo recurso compiten por el mismo puesto en la simulación.
rot-capacidade_ajuda = Cuántas unidades atiende el recurso al mismo tiempo.
rot-tempo_ajuda = Cuánto tarda la operación por unidad, como distribución. En la misma unidad de tiempo de la simulación.
rot-setup_ajuda = El tiempo de preparar el recurso cuando cambia el producto. Sin marcar: sin preparación.
car-nominal_ajuda = El valor que debería tener la medida.
car-lie_ajuda = Límite inferior de especificación: por debajo, la pieza se rechaza. Vacío: no hay.
car-lse_ajuda = Límite superior de especificación: por encima, la pieza se rechaza. Vacío: no hay.
car-classe_ajuda = Cuánto pesa una desviación: crítica afecta la seguridad o la función, mayor afecta el uso, menor casi no se nota.
car-operacao_ajuda = La operación donde nace la medida. Calidad mide en su puesto.
car-cpk_coluna_ajuda = El último estudio de capacidad que volvió de UTSim Qualidade: verde de 1,33 hacia arriba, amarillo de 1,00 a 1,33, rojo por debajo de 1,00.

## herramientas en el Inicio y estudios aislados
ini-ferramentas = Herramientas
ini-ferramentas_texto = Cada herramienta se abre sola, en un estudio en blanco o con un ejemplo. Guarda cuando quiera y puede llevar el estudio a un proyecto después.
ini-em_branco = En blanco
ini-em_branco_ajuda = Abre un estudio vacío solo de esta herramienta. Antes, pregunta el nombre. No se graba nada hasta que guarde.
ini-exemplo = Ejemplo
ini-exemplo_ajuda = Abre la herramienta ya rellenada con el ejemplo de la bicicleta, para ver cómo funciona.
ini-aberta = abierta ahora
fer-requisitos = Requisitos
fer-requisitos_texto = Escriba lo que el producto debe cumplir, dígalo en números y siga lo que ya se probó.
fer-qfd = Casa de la calidad
fer-qfd_texto = Cruce lo que el cliente quiere con las características técnicas y vea qué pesa más.
fer-fases = Fases y puertas
fer-fases_texto = Divida el trabajo en fases con entregables, lista de verificación y aprobadores, y decida en cada puerta.
fer-estrutura = Estructura del producto
fer-estrutura_texto = Monte la lista de materiales por niveles, con las cantidades y las variantes del producto.
fer-roteiros = Rutas y características
fer-roteiros_texto = Describa las operaciones de cada ítem, con recursos y tiempos, y las medidas críticas con límites.
fer-simulacao = Línea para la simulación
fer-simulacao_texto = Vea la línea que piden las rutas, simule para hallar el cuello de botella y genere el modelo de UTSim.
app-estudo = Estudio de una herramienta
app-so_no_projeto = Las revisiones están en la carpeta de un proyecto. Esto es el estudio de una herramienta, en un solo archivo.
app-salvo_em_arquivo = Guardado en { $arquivo }. De aquí en adelante el estudio se guarda solo.
app-ver_exemplo = Ver un ejemplo
ab-abrir_estudo = Abrir estudio
ab-abrir_estudo_ajuda = Elija el archivo de un estudio que ya existe (.estudo.json).
ab-escolha_estudo = Elija el archivo del estudio
ab-filtro_estudo = Estudio de UTSim Produto (.json)
ab-salvar_estudo = Guardar el estudio
ab-nome_do_estudo = Nombre del estudio
ab-sera_criado = Se creará el archivo: { $pasta }
rot-criar_item = Crear el primer ítem
rot-nome_item = Nombre del ítem
rot-itens = Ítems…
rot-itens_ajuda = Abre la Estructura, donde están todos los ítems del producto.
car-nome_padrao = Característica { $n }
var-primeira = Crear la primera variante
var-nome_padrao = Variante 1
pm-vazio_como = Para cambiar un requisito aprobado, escriba el título de la solicitud en el campo de arriba y haga clic en Abrir solicitud.

## del estudio al proyecto y las herramientas conversando
fas-evidencia = Evidencia
fas-evidencia_ajuda = Vincula este ítem a un dato del proyecto. La app muestra al lado cuántos ya están; marcar el ítem sigue siendo cosa suya.
regra-nenhuma = Sin evidencia del proyecto
regra-requisitos_cliente = Requisitos del cliente aprobados
regra-especificados = Requisitos con especificación
regra-verificados = Requisitos verificados
regra-estrutura = Productos con lista de materiales
regra-roteiros = Ítems fabricados con ruta
regra-caracteristicas = Características completas
regra-capacidade = Características con Cpk de 1,33 o más
regra-modelo = Modelo de la simulación al día
ev-contagem = { $regra }: { $feito } de { $total }
ev-nada = { $regra }: el proyecto aún no tiene qué comprobar
ev-abrir_ajuda = Abre la herramienta donde esto se resuelve.
qfd-levar = Llevar a los requisitos
qfd-levar_ajuda = Crea un requisito del cliente para cada necesidad nueva y un requisito técnico para cada característica técnica nueva, con el objetivo como especificación.
qfd-levar_nada = Todo lo que está en la casa ya está en los requisitos.
qfd-levado = Fueron a los requisitos: { $clientes } del cliente y { $tecnicos } técnicos.
qfd-ligado = Requisito { $codigo }
qfd-solto = Aún no está en los requisitos.
req-na_casa_peso = peso { $peso } para el cliente
req-na_casa_importancia = importancia { $pct } %, posición { $ordem }
req-criar_car = Crear
req-criar_car_ajuda = Crea la característica crítica de esta especificación, con los mismos límites, para seguirla en el proceso (operación y Cpk).
req-criar_car_sem_numero = Rellene antes el objetivo o un límite.
req-igualar = Igualar
req-igualar_ajuda = La característica vinculada tiene límites distintos de los de esta especificación. Igualar copia los de aquí a ella.
req-car_criada = Característica creada con los límites de la especificación. Está en la pantalla Características.
req-car_igualada = La característica quedó con los límites de la especificación.
ras-caracteristica = Característica
car-requisito = Requisito
car-requisito_ajuda = El requisito cuya especificación creó esta característica.
lev-botao = Llevar a un proyecto…
lev-botao_ajuda = Convierte este estudio en un proyecto, o une lo que hay en él a un proyecto que ya existe.
lev-titulo = Llevar a un proyecto
lev-explicacao = Un proyecto reúne todas las herramientas en una carpeta, con revisiones y diario. Hay dos caminos:
lev-virar = Convertir en proyecto
lev-virar_ajuda = Este estudio gana las demás herramientas. Luego elige el nombre y la carpeta del proyecto. El archivo del estudio queda donde está.
lev-juntar = Unir a un proyecto que existe…
lev-juntar_ajuda = Elija la carpeta del proyecto. Lo que hay en este estudio entra en él, sin quitar nada de lo que ya está allí.
lev-virou = El estudio se convirtió en un proyecto. Elija el nombre y la carpeta para guardarlo.
lev-juntado = El estudio entró en el proyecto { $projeto }. { $resumo }.
lev-trazido = El estudio entró en este proyecto. { $resumo }. Ctrl+Z deshace.
lev-vazio = El estudio estaba vacío: no entró nada.
lev-fases_mantidas = las fases del proyecto ya tenían trabajo y quedaron como estaban
lev-trazer = Traer un estudio…
lev-trazer_ajuda = Elija el archivo de un estudio (.estudo.json): lo que hay en él entra en este proyecto, sin quitar nada de lo que ya está aquí.

## simular en la app y el informe de cada herramienta
sim-simular = Simular ahora
sim-simular_ajuda = Ejecuta la línea aquí mismo, con el motor de UTSim y los parámetros de arriba. Nada va a un archivo.
sim-simulando = Simulando…
sim-simulado = Simulación terminada: media de { $n } réplicas.
sim-resultado = Resultado de la simulación
sim-resultado_explicacao = Media de { $n } réplicas. Los tiempos están en la unidad de las rutas.
sim-res_para_tras = Las rutas o la corrida cambiaron después de esta simulación. Simule de nuevo para actualizar.
sim-kpi_saida = Salieron por corrida
sim-kpi_saida_det = de { $chegaram } que llegaron; entre { $min } y { $max }
sim-kpi_cadencia = Una salida cada
sim-kpi_atravessamento = Tiempo de atravesamiento
sim-kpi_atravessamento_det = mayor: { $max }
sim-kpi_gargalo = Cuello de botella medido
sim-ocupacao = ocupación { $pct } %
sim-col_ocupacao = Ocupación
sim-col_fila = Cola media
sim-col_fila_max = Cola máxima
sim-col_espera = Espera media
sim-col_atendidos = Atendidos
sim-saturada = La línea no da abasto con la llegada: { $recurso } trabaja todo el tiempo y la cola crece hasta el final de la corrida. Aumente su capacidad, reduzca el tiempo de proceso o aumente el intervalo entre llegadas.
sim-por_fluxo = Por variante
sim-col_fluxo = Variante
sim-col_produzidos = Salieron
sim-estimativa = Estimación por la media de los tiempos
sim-medido = Medido en la simulación
app-relatorio = Informe
app-relatorio_ajuda = Graba el informe de esta herramienta en HTML y PDF, en la carpeta relatorios junto al proyecto o al estudio.
app-relatorio_salve = Guarde antes: el informe queda en la carpeta relatorios, junto al proyecto o al estudio.
rel-codigo = Código
rel-versao = Versión
rel-qfd_legenda = ● fuerte (9) · ○ media (3) · △ débil (1). La importancia de cada característica técnica es la suma de peso × relación.
rel-sentido = Sentido
rel-pronto = Listo
rel-componentes = Componentes
rel-explosao = Explosión
rel-nivel = Nivel
rel-quantidade = Cantidad
rel-limites = Límites
rel-carga = Carga estimada
rel-sem_corrida = Ninguna simulación hecha todavía: la pantalla de la simulación tiene el botón Simular ahora.

## el siguiente paso en la barra de abajo
app-proximo = Siguiente: { $tela }
app-proximo_ajuda = El siguiente paso en el camino de quien monta el proyecto. La barra lateral lleva a cualquier pantalla.

## el nombre del estudio al comienzo
ini-nome_titulo = Nuevo estudio: { $ferramenta }
ini-nome_ajuda = El nombre aparece en la barra lateral, en los informes y en el archivo, cuando guarde. Puede dejarlo en blanco y ponerlo al guardar.
ini-comecar = Empezar

## AMFE de diseño y de proceso
app-fmea = AMFE
fer-fmea = AMFE
fer-fmea_texto = Liste lo que puede fallar en el producto y en el proceso, póngale nota y vea dónde actuar primero.
vis-fmea = Lo que puede fallar en el producto y en el proceso, y qué hacer antes de que falle.
regra-fmea_projeto = Filas del AMFE de diseño resueltas
regra-fmea_processo = Filas del AMFE de proceso resueltas
fmea-titulo = AMFE
fmea-explicacao = Lo que puede fallar, por qué y qué hacer antes de que falle. Cada fila recibe la severidad (S), la ocurrencia (O) y la detección (D), de 1 a 10, y la app calcula el NPR y la prioridad de acción. La lista viene en el orden de actuar.
fmea-npr = NPR
fmea-tipo_projeto = De diseño
fmea-tipo_processo = De proceso
fmea-ap_alta = Alta
fmea-ap_media = Media
fmea-ap_baixa = Baja
fmea-ap_alta_ajuda = Hay que actuar: reduzca la ocurrencia o mejore la detección, o registre por qué bastan los controles de hoy.
fmea-ap_media_ajuda = Conviene actuar: busque una acción que reduzca la ocurrencia o mejore la detección.
fmea-ap_baixa_ajuda = Los controles de hoy bastan. Actuar es opcional.
fmea-ap = Prioridad
fmea-prioridade = Prioridad de acción: { $ap }
fmea-nova = Nueva fila
fmea-trazer_itens = Traer los ítems de la estructura
fmea-trazer_itens_ajuda = Crea una fila para cada producto, montaje y pieza de la estructura que aún no tiene ninguna.
fmea-trazer_operacoes = Traer las operaciones de las rutas
fmea-trazer_operacoes_ajuda = Crea una fila para cada operación de las rutas que aún no tiene ninguna.
fmea-trazer_nada = Todo lo que hay en el proyecto ya tiene fila.
fmea-trazidas = Filas creadas: { $n }. Escriba en cada una cómo puede fallar.
fmea-vazio_titulo = Ninguna fila todavía
fmea-vazio_projeto = En el AMFE de diseño, cada fila parte de un ítem y de su función: lo que puede dejar de hacer, qué ocurre y por qué.
fmea-vazio_processo = En el AMFE de proceso, cada fila parte de una operación: lo que puede salir mal en ella, qué ocurre y por qué.
fmea-sem_nota = Sin nota: { $n }
fmea-sem_acao = Prioridad alta sin acción: { $n }
fmea-criticas_sem_controle = Severidad 9 o 10 sin característica crítica: { $n }
fmea-sem_modo = (sin modo de fallo)
fmea-a_avaliar = por evaluar
fmea-excluir = Eliminar fila
fmea-confirmar_excluir = ¿Eliminar esta fila del AMFE?
fmea-excluida = Fila eliminada. Ctrl+Z deshace.
fmea-depois_da_acao = Después de la acción: NPR { $antes } → { $depois }
fmea-falta_nota = Ponga las tres notas (S, O y D) para ver el NPR y la prioridad de acción.
fmea-passo_falha = Qué puede fallar
fmea-passo_falha_ajuda = La función o la etapa, cómo falla y qué ocurre cuando falla.
fmea-item = Ítem
fmea-item_ajuda = El ítem de la estructura que analiza esta fila.
fmea-operacao = Operación
fmea-operacao_ajuda = La operación de la ruta que analiza esta fila.
fmea-funcao = Función
fmea-funcao_ajuda = Lo que el ítem debe hacer.
fmea-funcao_dica = ej.: sostener al ciclista
fmea-etapa = Etapa
fmea-etapa_ajuda = La etapa del proceso.
fmea-etapa_dica = ej.: soldar el cuadro
fmea-modo = Modo de fallo
fmea-modo_ajuda = Cómo deja de cumplirse la función, o cómo sale mal la etapa.
fmea-modo_dica = ej.: grieta en la soldadura
fmea-efeito = Efecto
fmea-efeito_ajuda = Lo que el cliente o la etapa siguiente percibe cuando falla.
fmea-efeito_dica = ej.: el cuadro se rompe en uso
fmea-s = Severidad (S)
fmea-s_ajuda = La gravedad del efecto. 1: nadie lo nota. 4 a 6: el cliente queda insatisfecho. 7 y 8: el producto pierde la función. 9 y 10: riesgo para la seguridad o incumple la ley.
fmea-passo_causa = Por qué
fmea-passo_causa_ajuda = La causa del fallo y la probabilidad de que ocurra.
fmea-causa = Causa
fmea-causa_ajuda = Lo que hace que ocurra el fallo.
fmea-causa_dica = ej.: cordón de soldadura demasiado fino
fmea-o = Ocurrencia (O)
fmea-o_ajuda = La probabilidad de que ocurra la causa. 1: casi imposible. 4 a 6: de vez en cuando. 7 y 8: con frecuencia. 9 y 10: casi siempre.
fmea-passo_controles = Lo que ya lo controla
fmea-passo_controles_ajuda = Lo que existe hoy para que la causa no ocurra y para atrapar el fallo antes que el cliente.
fmea-prevencao = Prevención
fmea-prevencao_ajuda = Lo que existe hoy para que la causa no ocurra.
fmea-deteccao = Detección
fmea-deteccao_ajuda = Lo que existe hoy para atrapar el fallo antes de que llegue al cliente.
fmea-d = Detección (D)
fmea-d_ajuda = La probabilidad de que el control lo deje pasar. 1: lo atrapa siempre. 4 a 6: lo atrapa la mayoría de las veces. 7 y 8: lo atrapa a veces. 9 y 10: no hay control, o no lo atrapa.
fmea-controles = Controles
fmea-passo_acao = Qué hacer
fmea-passo_acao_ajuda = La acción que reduce la ocurrencia o mejora la detección, quién la hace y hasta cuándo.
fmea-pede_acao = Prioridad alta: escriba la acción recomendada, o por qué bastan los controles de hoy.
fmea-acao = Acción recomendada
fmea-acao_ajuda = Qué hacer para que el fallo ocurra menos o se atrape antes.
fmea-responsavel = Responsable
fmea-prazo = Plazo
fmea-passo_depois = Después de la acción
fmea-passo_depois_ajuda = Lo que se hizo y las notas revisadas. Deje en blanco la nota que no cambió.
fmea-acao_tomada = Acción tomada
fmea-acao_tomada_ajuda = Lo que se hizo de verdad.
fmea-s2 = S revisada
fmea-o2 = O revisada
fmea-d2 = D revisada
fmea-revista_ajuda = La nota después de la acción. En blanco: sigue valiendo la de antes.
fmea-ligacoes = Vínculos
fmea-requisito = Requisito
fmea-requisito_ajuda = El requisito que deja de cumplirse cuando ocurre este fallo.
fmea-caracteristica = Característica
fmea-caracteristica_ajuda = La característica crítica que controla este fallo en el proceso.
fmea-criar_car = Crear característica
fmea-criar_car_ajuda = Crea la característica crítica que controla este fallo, en la operación y el ítem de la fila. El nominal y los límites se rellenan en la pantalla Características.
fmea-critica_sem_controle = Severidad 9 o 10: este fallo pide una característica crítica que lo controle.
fmea-car_criada = Característica creada. Rellene el nominal y los límites en la pantalla Características.
fmea-linhas = Filas
fmea-rel_legenda = NPR = S × O × D. La prioridad de acción mira primero la severidad, después la ocurrencia y la detección; las filas vienen en el orden de actuar.
ex-fmea_f1 = Sostener al ciclista
ex-fmea_m1 = Grieta en la soldadura del cuadro
ex-fmea_e1 = El cuadro se rompe en uso y el ciclista se cae
ex-fmea_c1 = Cordón de soldadura demasiado fino
ex-fmea_p1 = Especificación del cordón de 3 mm
ex-fmea_d1 = Ensayo de fatiga en el prototipo
ex-fmea_a1 = Ensayar tres cuadros hasta 100 mil ciclos
ex-fmea_f2 = Frenar bajo la lluvia
ex-fmea_m2 = Frenada larga en pista mojada
ex-fmea_e2 = La bicicleta no se detiene a tiempo
ex-fmea_c2 = La zapata de freno se endurece con el frío
ex-fmea_m3 = Cordón con porosidad
ex-fmea_e3 = Soldadura débil: el cuadro no pasa el ensayo
ex-fmea_c3 = Tubo con aceite de corte
ex-fmea_p3 = Limpieza de los tubos antes de soldar
ex-fmea_d3 = Inspección visual de todas las piezas
ex-fmea_a3 = Lavar los tubos en desengrasante
ex-fmea_t3 = Lavadora instalada antes de la soldadura
ex-fmea_m4 = Tubo cortado fuera de la longitud
ex-fmea_c4 = Tope de la sierra desajustado
ex-fmea_p4 = Comprobar el tope en cada cambio
ex-fmea_d4 = Calibre pasa-no pasa

## la línea no serial: estaciones en paralelo, desvíos, retrabajo y desecho
rot-rede = Estaciones en paralelo y desvíos
rot-paralelas_ajuda = Una estación en paralelo es otro puesto que hace la misma operación, con su propio tiempo. La pieza va al que esté libre, y los puestos comparten la misma cola.
rot-nova_paralela = Estación en paralelo
rot-retrabalho = Retrabajo
rot-retrabalho_ajuda = La parte de las piezas que vuelve después de esta operación, para rehacer.
rot-volta_para = vuelve a
rot-volta_esta = esta operación
rot-refugo = Desecho
rot-refugo_ajuda = La parte de las piezas que sale de la línea después de esta operación.
sim-paralelo = en paralelo
sim-volta = vuelve { $pct } % a { $recurso }
sim-refugo_pct = desecho { $pct } %
sim-kpi_refugo = Desecho por corrida
sim-kpi_refugo_det = { $pct } % de lo que llegó
sim-mesma_fila = misma cola
sim-paralela_de = en paralelo con { $recurso }
sim-exemplo_rede = Ejemplo con desvíos
sim-rede_ajuda = La línea no es en serie: cada flecha muestra por dónde sigue una variante, y la carga cuenta solo lo que pasa por cada puesto, con las vueltas del retrabajo.
exp-desvio_demais = { $fluxo }: en { $operacao }, el retrabajo y el desecho suman más del 95 %; se redujeron al 95 %.
exr-cadeira = Silla de oficina
exr-estrutura = Estructura
exr-braco = Apoyabrazos
exr-assento = Asiento
exr-sem_braco = Sin apoyabrazos
exr-com_braco = Con apoyabrazos
exr-op_soldar = Soldar estructura
exr-op_pintar = Pintar
exr-op_injetar = Inyectar apoyabrazos
exr-op_inspecionar = Inspeccionar
exr-rec_solda2 = Soldadura 2
exr-rec_cabine = Cabina de pintura
exr-rec_injetora = Inyectora
exr-rec_inspecao = Inspección

## El montaje en paralelo: los componentes hechos a la vez y la unión
sim-montagem = Los componentes se hacen
sim-montagem_serie = uno después del otro
sim-montagem_paralelo = a la vez, y se unen en el montaje
sim-montagem_ajuda = Uno después del otro: la misma pieza pasa por la ruta de cada componente y después por la del producto. A la vez: cada componente con ruta tiene su línea, en las cantidades de la estructura, y todos se unen antes de la primera operación del ítem que los recibe.
sim-junta = une { $itens }
sim-refugo_repoe = desecho { $pct } %, con reposición
sim-kpi_repostas = Piezas repuestas por corrida
sim-kpi_repostas_det = componentes desechados y hechos de nuevo
sim-juncao_ajuda = Montaje en paralelo: cada componente con ruta tiene su línea, que empieza cuando llega el pedido (en la llegada, o en el círculo pequeño). El rombo marca dónde se unen las piezas, en las cantidades de la estructura. La carga cuenta las cantidades y las piezas repuestas.
rel-juncao = Montaje en paralelo
rel-juncao_item = Ítem montado
rel-juncao_recebe = Une
rel-juncao_antes = Antes de
exp-quantidade_inteira = { $fluxo }: { $item } entra { $quantidade } veces en la estructura; la unión usa { $usada }.
exp-volta_outro_trecho = { $fluxo }: el retrabajo de { $operacao } volvería a la línea de otro componente; con el montaje en paralelo, rehace la propia operación.

## El montaje en paralelo en un modelo que ya existe
exp-juncao_fora_do_modelo = El modelo no tiene el montaje en paralelo: los tiempos se grabaron como en la línea en serie. Genere el modelo de nuevo para tener la unión.
exp-juncao_so_no_modelo = El modelo tiene el montaje en paralelo y el producto no: los tiempos se grabaron como en la línea en serie. Genere el modelo de nuevo.
exp-juncao_diferente = { $objeto }: la unión del modelo no es la del producto; las cantidades de la unión quedaron como estaban. Genere el modelo de nuevo.
