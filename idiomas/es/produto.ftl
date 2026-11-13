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
app-aberto = Proyecto abierto: { $pasta }
app-nao_abriu = No se pudo abrir { $pasta }: { $erro }
app-gravado = guardado
app-gravando = guardando…
app-revisao_n = revisión { $n }
app-revisao_gravada = Revisión { $n } guardada.
app-gravar_revisao = Guardar revisión
app-gravar_revisao_ajuda = Guarda una copia del proyecto tal como está ahora, que nunca cambia (en la carpeta revisoes).

## abertura

ab-abrir = Abrir proyecto
ab-abrir_ajuda = Elija la carpeta de un proyecto de producto que ya existe.
ab-novo = Nuevo proyecto
ab-novo_ajuda = Cree una carpeta nueva para un producto, con las fases estándar.
ab-continuar = Continuar
ab-continuar_ajuda = Vuelva al proyecto abierto.
ab-nada_aberto_ainda = Ningún proyecto abierto todavía.
ab-precisa_nome = Escriba su nombre antes.
ab-recentes = Proyectos recientes
ab-onde_explicacao = Cada proyecto es una carpeta con el archivo produto.json y las revisiones. La carpeta puede estar en Google Drive para que el equipo vea el mismo proyecto.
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
req-explicacao = Lo que el producto debe cumplir, de dónde viene y cómo se prueba. Un requisito nuevo entra debajo del elegido.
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
req-ver_metodo = Método
req-ver_descricao = Descripción
req-ver_spec = Verifica
req-ver_todo = todo el requisito
req-ver_resultado = Resultado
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
ras-cobertura = Verificados: { $pct }%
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
qfd-explicacao = Lo que quiere el cliente (filas, con peso de 1 a 5) frente a las características técnicas (columnas). Haga clic en una celda para cambiar la relación.
qfd-nova_necessidade = Nueva necesidad
qfd-nova_tecnica = Nueva característica técnica
qfd-trazer_requisitos = Traer requisitos del cliente
qfd-trazer_ajuda = Crea una fila por cada requisito del cliente que aún no está aquí.
qfd-legenda = ● fuerte (9)   ○ media (3)   débil (1)   · ninguna.   ▲ aumentar   ◎ objetivo   ▼ disminuir
qfd-vazio = Cree al menos una necesidad y una característica técnica.
qfd-necessidade = Necesidad del cliente
qfd-peso = Peso
qfd-tecnica_dica = característica
qfd-necessidade_dica = necesidad
qfd-fraca = Ninguna característica técnica atiende bien esta necesidad.
qfd-importancia = Importancia

## fases.rs

fas-titulo = Fases y compuertas
fas-explicacao = Cada fase termina en una compuerta. Con las entregas hechas, la lista de verificación completa y los aprobadores de acuerdo, la compuerta decide: seguir, retener, volver o detener.
fas-vazio = Ninguna fase. Cree la primera.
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
fas-remover_fase = Quitar esta fase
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
fas-registrar_decisao = Registrar decisión
fas-decisao_registrada = Decisión de la compuerta registrada.
fas-linha_do_tempo = Línea de tiempo
fas-sem_decisoes = Ninguna decisión de compuerta todavía.

## estrutura.rs

est-titulo = Estructura del producto
est-explicacao = Los ítems y la lista de materiales en varios niveles. Un ítem nuevo entra como componente del ítem elegido.
est-novo_dica = nombre del ítem nuevo
est-adicionar = Añadir ítem
est-vazio = Ningún ítem todavía. Empiece por el producto.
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
est-nivel = Nivel
est-item = Ítem
est-qtd_por_unidade = Cantidad

## variantes

var-titulo = Variantes
var-explicacao = El mismo producto con opciones: componentes cambiados, quitados o adicionales. La demanda dice cuánto de cada una entra en la simulación.
var-nova_dica = nombre de la variante
var-adicionar = Añadir variante
var-sem_produto = Cree antes un ítem de tipo producto en la Estructura.
var-vazio = Ninguna variante: la simulación usa cada producto tal como está.
var-nome = Nombre
var-produto = Producto
var-demanda = Demanda
var-pct = { $pct }% de la demanda
var-trocas = Cambios
var-tirar = (quitar)
var-nova_troca = Nuevo cambio
var-novo_extra = Componente adicional
var-excluir = Eliminar variante

## roteiros.rs

rot-titulo = Rutas
rot-explicacao = Las operaciones de cada ítem, en orden. El recurso se vuelve un procesador en el modelo de UTSim; los recursos con el mismo nombre son el mismo puesto.
rot-sem_itens = Cree antes los ítems en la Estructura.
rot-item = Ítem:
rot-nova_operacao = Nueva operación
rot-operacao_n = Operación { $n }
rot-vazio = Este ítem aún no tiene operaciones.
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
car-vazio = Ninguna característica todavía.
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
sim-explicacao = Las rutas se vuelven una línea en UTSim: una cola y un procesador por recurso, un tipo de ítem por variante y las características en los nodos.
sim-linha = La línea
sim-recurso = Recurso
sim-capacidade = Capacidad
sim-tempo_de = Tiempo medio: { $nome }
sim-mistura = La llegada mezcla las variantes según la demanda. Una variante que no pasa por un recurso tiene tiempo cero en él.
sim-corrida = La corrida
sim-intervalo = Intervalo medio entre llegadas
sim-duracao = Duración
sim-aquecimento = Calentamiento
sim-replicacoes = Réplicas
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
