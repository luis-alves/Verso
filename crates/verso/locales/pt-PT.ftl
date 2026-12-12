### Verso UI Localization (English)
### To add a new language, copy this file to `crates/verso/locales/<code>.ftl`,
### set `locale-name` to its autonym, and translate the messages.

## Locale Metadata

locale-name = Português
# Between the whole and the fractional part of a number: 6.1 MB.
decimal-separator = ,

## Common Actions & Switches

action-cancel = Cancelar
action-done = Concluído
action-ok = OK
action-reset-default = Repor predefinições
action-save = Guardar
common-cancel = Cancelar
common-cancelling = A cancelar…
common-close = Fechar
common-details = Detalhes
common-ok = OK
common-try-again = Tentar novamente
switch-off = Desligado
switch-on = Ligado

## Shared Formatting: Months & Dates

month-short-1 = Jan
month-short-2 = Fev
month-short-3 = Mar
month-short-4 = Abr
month-short-5 = Maio
month-short-6 = Jun
month-short-7 = Jul
month-short-8 = Ago
month-short-9 = Set
month-short-10 = Out
month-short-11 = Nov
month-short-12 = Dez
month-long-1 = Janeiro
month-long-2 = Fevereiro
month-long-3 = Março
month-long-4 = Abril
month-long-5 = Maio
month-long-6 = Junho
month-long-7 = Julho
month-long-8 = Agosto
month-long-9 = Setembro
month-long-10 = Outubro
month-long-11 = Novembro
month-long-12 = Dezembro
# A month after the day in a full date: 5 May 2026.
month-genitive-1 = Janeiro
month-genitive-2 = Fevereiro
month-genitive-3 = Março
month-genitive-4 = Abril
month-genitive-5 = Maio
month-genitive-6 = Junho
month-genitive-7 = Julho
month-genitive-8 = Agosto
month-genitive-9 = Setembro
month-genitive-10 = Outubro
month-genitive-11 = Novembro
month-genitive-12 = Dezembro
date-release = { $day } de { $month } de { $year }
clock-date = { $day } { $month } { $year }
clock-date-short = { $day } { $month }
clock-am = { $time } AM
clock-pm = { $time } PM
clock-since-today = hoje às { $time }
clock-since-yesterday = ontem às { $time }
clock-since-month-day = a { $day } de { $month }
clock-since-date = a { $day } de { $month } de { $year }
clock-ago-today = hoje
clock-ago-yesterday = ontem
clock-ago-days =
    { $count ->
        [one] há { $count } dia
       *[other] há { $count } dias
    }

## Shared Formatting: Durations, Sizes & Domain Labels

duration-under-min = < 1 min
duration-min = { $minutes } min
duration-hours = { $hours } h
duration-hours-min = { $hours } h { $minutes } min
size-gb = { $value } GB
size-mb = { $value } MB
book-series-number = { $series } · Livro { $number }
browse-folders = Pastas
browse-all-books = Todos os livros
browse-authors = Autores
browse-series = Séries
browse-genres = Géneros
browse-status = Estado
browse-count-folders =
    { $count ->
        [one] { $count } pasta
       *[other] { $count } pastas
    }
browse-count-books =
    { $count ->
        [one] { $count } livro
       *[other] { $count } livros
    }
browse-count-authors =
    { $count ->
        [one] { $count } autor
       *[other] { $count } autores
    }
browse-count-series =
    { $count ->
        [one] { $count } série
       *[other] { $count } séries
    }
browse-count-genres =
    { $count ->
        [one] { $count } género
       *[other] { $count } géneros
    }
browse-count-groups =
    { $count ->
        [one] { $count } grupo
       *[other] { $count } grupos
    }
status-reading = Leitura
status-unread = Por ler
status-finished = Terminado
status-did-not-finish = Abandonado
library-unknown-author = Autor desconhecido
library-standalones = Avulsos
library-count-standalones =
    { $count ->
        [one] { $count } avulso
       *[other] { $count } avulsos
    }
library-language-unknown = Desconhecido
library-language-detected = { $language } (detetado)
library-language-detected-tagged = { $language } (detetado; marcado como { $tagged })
language-name-af = Africanês
language-name-ak = Akan
language-name-sq = Albanês
language-name-am = Amárico
language-name-ar = Árabe
language-name-hy = Arménio
language-name-az = Azerbaijano
language-name-eu = Basco
language-name-be = Bielorrusso
language-name-bn = Bengali
language-name-bs = Bósnio
language-name-br = Bretão
language-name-bg = Búlgaro
language-name-my = Birmanês
language-name-ca = Catalão
language-name-zh = Chinês
language-name-hr = Croata
language-name-cs = Checo
language-name-da = Dinamarquês
language-name-nl = Neerlandês
language-name-en = Inglês
language-name-eo = Esperanto
language-name-et = Estónio
language-name-fo = Feroês
language-name-fi = Finlandês
language-name-fr = Francês
language-name-fy = Frísio
language-name-gl = Galego
language-name-ka = Georgiano
language-name-de = Alemão
language-name-el = Grego
language-name-gu = Guzerate
language-name-he = Hebraico
language-name-hi = Hindi
language-name-hu = Húngaro
language-name-is = Islandês
language-name-id = Indonésio
language-name-ga = Irlandês
language-name-it = Italiano
language-name-ja = Japonês
language-name-jv = Javanês
language-name-kn = Canarês
language-name-kk = Cazaque
language-name-km = Khmer
language-name-ko = Coreano
language-name-ky = Quirguiz
language-name-lo = Laosiano
language-name-la = Latim
language-name-lv = Letão
language-name-lt = Lituano
language-name-lb = Luxemburguês
language-name-mk = Macedónio
language-name-ms = Malaio
language-name-ml = Malaiala
language-name-mt = Maltês
language-name-mr = Marata
language-name-mn = Mongol
language-name-ne = Nepalês
language-name-no = Norueguês
language-name-nb = Norueguês Bokmål
language-name-nn = Norueguês Nynorsk
language-name-oc = Occitano
language-name-or = Oriá
language-name-fa = Persa
language-name-pl = Polaco
language-name-pt = Português
language-name-pa = Punjabi
language-name-ro = Romeno
language-name-ru = Russo
language-name-gd = Gaélico escocês
language-name-sr = Sérvio
language-name-sn = Shona
language-name-si = Cingalês
language-name-sk = Eslovaco
language-name-sl = Esloveno
language-name-es = Espanhol
language-name-sw = Suaíli
language-name-sv = Sueco
language-name-tl = Tagalo
language-name-tg = Tajique
language-name-ta = Tâmil
language-name-tt = Tártaro
language-name-te = Telugu
language-name-th = Tailandês
language-name-tr = Turco
language-name-tk = Turcomano
language-name-uk = Ucraniano
language-name-ur = Urdu
language-name-uz = Usbeque
language-name-vi = Vietnamita
language-name-cy = Galês
language-name-yi = Iídiche
language-name-zu = Zulu
sort-title = Título
sort-author = Autor
sort-series = Séries
sort-recently-read = Lidos recentemente
sort-recently-added = Adicionados recentemente
bar-item-chapter-title = Título do capítulo
bar-item-chapter-pages-left = Cap. e págs. restantes
bar-item-book-title = Título do livro
bar-item-author = Autor
bar-item-pages-left = Págs. restantes (cap.)
bar-item-page-in-chapter = Página no capítulo
bar-item-time-left-chapter = Tempo restante (cap.)
bar-item-percent = Percentagem
bar-item-page-total = Página / total
bar-item-book-page = Página do livro
bar-item-time-left-book = Tempo restante (livro)
bar-item-clock-24 = Relógio (24 h)
bar-item-clock-12 = Relógio (12 h)
bar-item-battery = Bateria
battery-level = { $percent }%
battery-level-charging = { $percent }% · A carregar
reader-bar-pages-left =
    { $count ->
        [one] Falta { $count } página
       *[other] Faltam { $count } páginas
    }
# Pages left after the chapter title in "Chapter and pages left"; keep it short.
reader-bar-chapter-pages-left =
    { $count ->
        [one] { $count } pág.
       *[other] { $count } págs.
    }
reader-bar-time-left-chapter = { $time } restantes no capítulo
reader-bar-time-left-book = { $time } restantes no livro
annotation-style-highlight = Destacar
annotation-style-underline = Sublinhar
annotation-style-strikethrough = Riscar
color-yellow = Amarelo
color-orange = Laranja
color-blue = Azul
color-pink = Rosa
color-green = Verde
auto-rotate-off = Desligado
auto-rotate-portrait = Vertical
auto-rotate-landscape = Horizontal
auto-rotate-all = Tudo

## Shared Formatting: Errors (Updates, Dictionaries, Sync, Network, SSH)

update-err-wifi-off = O Wi-Fi está desligado. Ligue-o para procurar.
update-err-not-connected = O Wi-Fi ainda não está ligado a uma rede.
update-err-no-connection = Não foi possível ligar ao Wi-Fi. Verifique se há uma rede guardada ao alcance.
update-err-timeout = O servidor de atualizações demorou demasiado a responder.
update-err-unreachable = Não foi possível contactar o servidor de atualizações. A rede tem ligação à Internet?
update-err-tls = Não foi possível estabelecer uma ligação segura. Verifique a data e a hora do { $device }.
update-err-not-found = Nenhuma versão encontrada no servidor de atualizações.
update-err-http-status = O servidor de atualizações teve um problema (erro { $code }).
update-err-too-large = O servidor de atualizações enviou um ficheiro demasiado grande.
update-err-insecure = O endereço de atualização não é seguro (HTTPS).
update-err-fetch-other = Não foi possível transferir as informações da versão.
update-err-no-keys = Esta compilação não tem chaves de lançamento, pelo que não pode verificar.
update-err-needs-newer = Esta atualização precisa de um Verso mais recente. Instale-a manualmente.
update-err-manifest = As informações da versão estão danificadas.
update-err-unsigned = Esta versão não está assinada pelo Verso e foi ignorada.
update-err-stale = O servidor apresentou uma versão mais antiga e foi ignorada.
update-err-unread = Não foi possível ler os registos de atualização do Verso. Tente dentro de um minuto.
update-err-unknown = A última verificação falhou.
update-status-checking = A verificar…
# $error is one of the update-err-* sentences; $tried and $checked are clock-since-* times.
update-status-error-tried = Tentativa { $tried }: { $error }
update-status-error-checked = { $error } Última verificação { $checked }.
update-status-error-tried-checked = Tentativa { $tried }: { $error } Última verificação { $checked }.
update-status-available = O Verso { $version } está disponível ({ $size }).
update-status-available-checked = O Verso { $version } está disponível ({ $size }). Verificado { $checked }.
update-status-available-skipped = O Verso { $version } está disponível ({ $size }). Ignorou esta versão.
update-status-available-skipped-checked = O Verso { $version } está disponível ({ $size }). Ignorou esta versão. Verificado { $checked }.
update-status-up-to-date = Atualizado. Verificado { $checked }.
update-status-never-checked = Ainda não verificado.
update-dl-title-wifi-off = Wi-Fi desligado
update-dl-title-not-connected = Wi-Fi não ligado
update-dl-title-no-connection = Não foi possível ligar ao Wi-Fi
update-dl-title-tls = Ligação segura falhou
update-dl-title-server = Servidor de atualizações inacessível
update-dl-title-verification = Falha na verificação da atualização
update-dl-title-refused = Não é possível instalar esta atualização
update-dl-title-unread = Não foi possível ler os registos
update-dl-title-low-battery = Bateria fraca
update-dl-title-no-space = Espaço insuficiente
update-dl-title-up-to-date = Já está atualizado
update-dl-title-newer = Saiu uma versão mais recente
update-dl-title-update-first = Atualize o Verso primeiro
update-dl-title-already-installed = Já instalado
update-dl-title-unavailable = Indisponível
update-dl-title-already-removed = Já removido
update-dl-title-stopped = A transferência parou
update-dl-title-save = Não foi possível guardar a atualização
update-dl-title-cancelled = Atualização cancelada
update-dl-err-wifi-off = Ligue o Wi-Fi em Definições → Wi-Fi e transferência e tente novamente.
update-dl-err-not-connected = O Wi-Fi está ligado, mas ainda não aderiu a uma rede. Tente dentro de momentos.
update-dl-err-manifest = As informações da versão estavam danificadas; nada foi transferido. Tente mais tarde.
update-dl-err-unsigned = Esta versão não está assinada pelo Verso; nada foi transferido.
update-dl-err-low-battery = A bateria está a { $percent }%. Carregue até { $min }% ou ligue um carregador para atualizar.
update-dl-err-no-space = A atualização precisa de mais { $size } livres no { $device }. Remova alguns livros e tente novamente.
update-dl-err-disk-full = O armazenamento do { $device } encheu durante a transferência. Remova alguns livros e tente novamente.
update-dl-err-up-to-date = O Verso já está atualizado.
update-dl-err-release-changed = Entretanto saiu o Verso { $version }. Atualize novamente para o obter.
update-dl-err-module-update-first = Esta transferência precisa da versão mais recente do Verso. Atualize primeiro.
update-dl-err-module-installed = Esta transferência já está instalada.
update-dl-err-module-unknown = Esta transferência já não está disponível.
update-dl-err-not-installed = Esta transferência não está instalada.
update-dl-err-network = A transferência foi interrompida. Tente novamente para continuar.
update-dl-err-damaged = A atualização transferida estava danificada; nada foi alterado. Tente mais tarde.
update-dl-err-storage = Não foi possível guardar a atualização no armazenamento do { $device }.
update-dl-err-cancelled = Atualização cancelada.
dict-dl-err-not-found = A lista de dicionários não foi encontrada no servidor.
dict-dl-err-http-status = O servidor de dicionários teve um problema (erro { $code }).
dict-dl-err-unreachable = Não foi possível contactar o servidor de dicionários. A rede tem ligação à Internet?
dict-dl-err-catalog-newer = A lista de dicionários requer uma versão mais recente do Verso.
dict-dl-err-catalog-damaged = A lista de dicionários está danificada.
dict-dl-err-catalog-unsigned = A lista de dicionários não está assinada pelo Verso e foi ignorada.
dict-dl-err-stale = O servidor enviou uma lista de dicionários mais antiga, que foi ignorada.
dict-dl-err-not-offered = Este dicionário já não está disponível.
dict-dl-err-update-verso = Este dicionário requer o Verso { $version } ou mais recente.
dict-dl-err-low-battery = A bateria está a { $percent }%. Carregue até { $min }% ou ligue um carregador.
dict-dl-err-no-space = Precisa de { $needed } livres e tem { $free } livres. Remova alguns livros ou dicionários primeiro.
dict-dl-err-disk-full = O armazenamento encheu. Liberte algum espaço e tente novamente.
dict-dl-err-download = A transferência parou. Tente novamente para retomar onde ficou.
dict-dl-err-damaged = A transferência estava danificada; nada foi instalado. Tente novamente.
dict-dl-err-storage = Não foi possível guardar o dicionário: { $error }
dict-dl-err-not-installed = Este dicionário não está instalado.
dict-dl-err-cancelled = Cancelado.
sync-err-unauthorized = Utilizador ou palavra-passe incorretos
sync-err-forbidden = O servidor recusou o acesso
sync-err-too-many-requests = O servidor está ocupado
sync-err-status = O servidor respondeu { $code }
sync-err-network = Não foi possível contactar o servidor: { $error }
sync-err-unreadable = Não foi possível ler a resposta do servidor
sync-err-not-kept = O servidor não manteve a posição: verifique o endereço e o utilizador
sync-err-off = A sincronização está desligada
sync-err-no-login = Início de sessão do servidor não definido
sync-err-storage = Não foi possível ler o estado guardado da sincronização
sync-addr-spaces = Um endereço não pode conter espaços
sync-addr-scheme = Comece o endereço com https:// ou http://
translate-key-too-long = A chave API é demasiado longa.
translate-key-invalid = Não parece ser uma chave API do DeepL.
net-err-wifi-off = Não foi possível desligar o Wi-Fi
net-err-wifi-on = Não foi possível ligar o Wi-Fi
net-err-bluetooth-switch = Não foi possível alterar o Bluetooth
net-err-bluetooth-on = Não foi possível ligar o Bluetooth
net-err-bluetooth-off = Não foi possível desligar o Bluetooth
net-err-wifi-ssh = Não foi possível alterar Wi-Fi ou SSH
net-err-ssh-stop-wifi-on = Não foi possível parar o SSH. Wi-Fi mantido ligado.
net-err-ssh-start = Não foi possível iniciar o SSH
net-err-ssh-stop = Não foi possível parar o SSH
ssh-not-installed = Não instalado ({ $path } em falta)
ssh-no-keys = Sem chaves SSH: adicione uma em { $path }

## App Shell, Prompts, Sleep, Reports & Screenshots

exit-title = Sair do Verso?
exit-button = Sair
exit-message = Vai regressar ao ecrã inicial do { $device }.
exit-ssh-title = O SSH continua ativo
exit-ssh-message = O SSH continuará ativo após fechar o Verso. Pare-o ou saia mantendo-o ligado.
exit-ssh-stopping = A parar o SSH…
exit-stop-and-exit = Parar e sair
exit-stop-ssh-failed = Não foi possível parar o SSH. Tente novamente ou escolha Sair.
usb-title = USB ligado
usb-message =
    { $device ->
        [Kindle] O Verso mantém os seus livros disponíveis durante o carregamento. Saia para transferir livros do computador.
       *[other] O Verso mantém os seus livros disponíveis durante o carregamento. Saia para o { $device } para ligar ao computador e transferir livros.
    }
usb-exit-button =
    { $device ->
        [Kindle] Sair para ligar ao computador
       *[other] Sair para o { $device }
    }
usb-keep-reading = Continuar a ler
sleep-refused-downloading = Não pode suspender durante uma transferência
sleep-refused-kept-awake = Não pode suspender com Manter acordado ligado
sleep-refused-failed = Não foi possível suspender o { $device }
report-saved = Relatório guardado: { $name }
report-failed = Não foi possível criar o relatório
report-sheet-title = Relatório de problemas guardado
report-sheet-saved =
    Guardado em:
    { $path }

    Copie-o em Transferir Wi-Fi → Ficheiros → Relatórios (ou por USB) e anexe-o a um relatório de erro. Os nomes dos livros foram removidos.

screenshot-countdown =
    { $count ->
        [one] Captura de ecrã em { $count } segundo — toque para cancelar
       *[other] Captura de ecrã em { $count } segundos — toque para cancelar
    }
screenshot-still-saving = Ainda a guardar a última captura de ecrã
screenshot-save-failed = Não foi possível guardar a captura de ecrã
screenshot-saved = Captura de ecrã guardada: { $name }
screenshot-no-space = Sem espaço suficiente para a captura de ecrã
screenshot-frozen = Não é possível guardar enquanto o Verso reinicia
toast-save-auto-rotate-failed = Não foi possível guardar a rotação automática
toast-save-auto-brightness-failed = Não foi possível guardar o brilho automático
toast-save-dark-mode-failed = Não foi possível guardar o modo escuro
toast-save-page-animation-failed = Não foi possível guardar a animação
toast-save-page-buttons-failed = Não foi possível guardar os botões de página
toast-save-orientation-failed = Não foi possível guardar a orientação
toast-creating-report = A criar relatório de diagnóstico…
toast-sync-setup-first = Configure a sincronização nas Definições primeiro
toast-syncing = A sincronizar…
toast-synced = Sincronizado
untested-title = Ainda não testado neste { $device }
untested-message = O Verso ainda não foi testado no { $model }. Se algo parecer errado, vá a Definições → Ajuda → Criar relatório de diagnóstico.
developer-title = Programador
developer-keep-awake = Manter acordado
developer-keep-awake-note = Sem suspensão automática até o { $device } reiniciar. Entretanto, o botão ligar/desligar e a capa magnética não funcionam.
developer-keep-awake-error = Não foi possível alterar Manter acordado

## Top Drawer & Rotation

tile-dark-mode = Escuro
tile-orientation = Orientação
tile-refresh = Refrescar
tile-transfer = Transferir Wi-Fi
tile-transfer-short = Transferir
tile-opds = OPDS
tile-settings = Definições
tile-sleep = Suspender
tile-exit = Sair
tile-report = Relatório
tile-page-animation = Animação de página
tile-swap-page-buttons = Trocar botões de página
tile-sync = Sincronização
tile-screenshot = Captura
tile-about = Acerca
drawer-turning-on = A ligar…
drawer-turning-off = A desligar…
drawer-auto = Auto
drawer-on = Ligado
drawer-off = Desligado
drawer-checking = A verificar…
drawer-unknown = Desconhecido
drawer-starting = A iniciar…
drawer-stopping = A parar…
drawer-unavailable = Indisponível
drawer-locked = Bloqueado
drawer-clear-screen = Limpar ecrã
drawer-web-app = App web
drawer-books-files = Livros e ficheiros
drawer-opds-sub = Catálogos
drawer-all-options = Opções
drawer-now = Agora
drawer-to-device = Para o { $device }
drawer-problem-report = Diagnóstico
drawer-ram-cpu = RAM e CPU
drawer-tile-animation = Animação
drawer-tile-swap-keys = Botões
drawer-tile-sync = Sincr.
drawer-in-seconds = Em { $seconds } s
drawer-wifi-off = Wi-Fi desligado
drawer-waiting-wifi = A aguardar Wi-Fi…
drawer-light = Luz
drawer-auto-brightness = Auto
drawer-warmth = Calor
drawer-rotation = Rotação
drawer-problems = Diagnóst.
orientation-portrait = Vertical
orientation-landscape = Horizontal
orientation-flipped = Invertido
orientation-upside-down = Invertido
orientation-left = Esquerda
orientation-landscape-left = Horizontal esq.
orientation-portrait-flipped = Vertical invertido
orientation-landscape-flipped = Horizontal invertido
rotation-tap-top = Toque no lado que deve ficar em cima.
rotation-auto-rotate = Rotação auto
keyboard-search = Procurar
pager-counter = { $current } de { $total }

## Contents, Footnote & Page View

# A note, synopsis or release notes that couldn't be laid out; $error is technical.
paged-text-error = Não foi possível paginar este texto: { $error }
contents-title = Índice
contents-leave-notes-out = Excluir notas do progresso
contents-loading = A carregar índice…
contents-empty = Este livro não tem índice
contents-count-in = Contar no progresso
contents-leave-out = Excluir do progresso
contents-page-position = p. { $label }
footnote-title = Nota
footnote-title-numbered = Nota { $label }
footnote-go-to = Ir para a nota
footnote-empty = Esta nota não tem texto.
page-view-title = Vista de página
page-view-view = Vista
page-view-crop = Recortar margens
page-view-contrast = Contraste
page-view-page = Página
page-view-width = Largura
page-view-columns = Colunas
page-view-grid = Grelha
page-view-panels = Painéis
page-view-direction = Direita para esquerda

## Folders, Folder Choice, Dictionary Folders & KOReader Import

folder-storage = Armazenamento do { $device }
folder-add-action = Adicionar esta pasta
folder-use-instead = Usar esta pasta em vez disso
folder-overridden = As pastas da biblioteca são definidas por VERSO_BOOKS.
folder-library-add-note = Os livros nesta pasta e nas suas subpastas aparecerão na biblioteca.
folder-library-narrow-note = A biblioteca mostrará apenas esta pasta em vez de { $outer }.
folder-library-already = Esta pasta já está na sua biblioteca.
folder-added = Adicionada { $name }
folder-library-uses = A biblioteca usa agora { $name }
folder-save-library-error = Não foi possível guardar as pastas da biblioteca
folder-picker-title = Adicionar pasta
folder-open-error = Não foi possível abrir esta pasta.
folder-up-to = Subir para { $folder }
folder-no-subfolders = Sem subpastas
folder-choice-no-books = Sem livros neste { $device }. Suporta EPUB, PDF, FB2, TXT, BD e Markdown (não AZW3/KFX/MOBI). Envie por Wi-Fi.
folder-choice-loose-cap = Mais de 1000 livros estão soltos na raiz do { $device }, fora de qualquer pasta, onde o Verso não procura. Mova-os para uma pasta por USB ou com Ficheiros em Transferir Wi-Fi.
folder-choice-loose =
    { $count ->
        [one] { $count } livro está solto na raiz do { $device }, fora de qualquer pasta, onde o Verso não procura. Mova-o para uma pasta por USB ou com Ficheiros em Transferir Wi-Fi.
       *[other] { $count } livros estão soltos na raiz do { $device }, fora de qualquer pasta, onde o Verso não procura. Mova-os para uma pasta por USB ou com Ficheiros em Transferir Wi-Fi.
    }
folder-choice-zero-books = Sem livros
folder-choice-cap-books = 1000+ livros
folder-choice-books-count =
    { $count ->
        [one] { $count } livro
       *[other] { $count } livros
    }
folder-choice-koreader-home = Pasta principal do KOReader
folder-choice-looking = A procurar livros neste { $device }…
folder-choice-inside-chosen = Está dentro de { $folder }, que já está escolhida
folder-choice-keep-one = Mantenha pelo menos uma pasta
dict-folder-verso-always = Esta é a pasta de dicionários do Verso, que está sempre incluída.
dict-folder-already = Já está nas pastas de dicionários como “{ $name }”.
dict-folder-max = O Verso pode pesquisar no máximo { $max } pastas. Remova uma primeiro.
dict-folder-search-note = O Verso vai procurar dicionários StarDict nesta pasta e nas suas subpastas.
dict-folder-already-simple = Já está nas suas pastas de dicionários.
dict-folder-save-error = Não foi possível guardar as pastas de dicionários
dict-folders-title = Pastas de dicionários
dict-folders-add-koreader = Adicionar pasta do KOReader
dict-folders-rescan = Reanalisar
dict-folders-downloads = Transferências
dict-folders-zero = Sem dicionários
dict-folders-count =
    { $count ->
        [one] { $count } dicionário
       *[other] { $count } dicionários
    }
dict-folders-not-installed = Não instalado
dict-folders-not-found = Não encontrado
dict-folders-unreadable = Não foi possível ler tudo · { $count }
dict-folders-limit = Demasiados ficheiros · { $count }
dict-folders-always-included = Sempre incluída · { $status }
dict-folders-limit-detail = O Verso parou de analisar aqui, pelo que alguns dicionários podem faltar.
dict-folders-verso-detail = O Verso procura sempre na sua própria pasta. Copie dicionários StarDict para aqui, em qualquer subpasta.
dict-folders-downloads-detail = Os dicionários de Obter dicionários são instalados aqui. Remova-os lá.
dict-folders-list-heading = Dicionários:
dict-folders-config-error = Não foi possível ler as definições das pastas de dicionários, pelo que só é pesquisada a pasta do Verso. Adicionar uma pasta substitui-as. { $error }
dict-folders-note = O Verso pesquisa nestas pastas e respetivas subpastas. Remover uma pasta não elimina nada. Toque numa pasta para ver detalhes.
dict-folder-removed = Removida { $name }
ko-import-title = Importar do KOReader
ko-import-action = Importar
ko-import-read-failed = Não foi possível ler os dados do KOReader.
ko-import-failed = Não foi possível importar do KOReader.
ko-import-save-failed =
    { $imported }, mas não foi possível guardar: { $error }.

ko-import-scanning = A ler dados do KOReader…
ko-import-scanning-progress = A ler dados do KOReader… { $done } de { $total }
ko-import-importing-progress = A importar progresso… { $done } de { $total }
ko-import-importing-highlights = A importar destaques… { $done } de { $total }
ko-import-done-none = Nada importado do KOReader
ko-import-done-progress =
    { $count ->
        [one] Progresso do KOReader importado para { $count } livro
       *[other] Progresso do KOReader importado para { $count } livros
    }
ko-import-done-highlights =
    { $count ->
        [one] Destaques do KOReader importados para { $count } livro
       *[other] Destaques do KOReader importados para { $count } livros
    }
ko-import-done-both =
    { $progress ->
        [one] Progresso do KOReader importado para { $progress } livro e destaques para { $highlights }
       *[other] Progresso do KOReader importado para { $progress } livros e destaques para { $highlights }
    }
ko-import-partial-progress =
    { $total ->
        [one] Progresso importado de { $done } de { $total } livro
       *[other] Progresso importado de { $done } de { $total } livros
    }
ko-import-partial-highlights =
    { $highlights-total ->
        [one] Destaques importados de { $highlights-done } de { $highlights-total } livro
       *[other] Destaques importados de { $highlights-done } de { $highlights-total } livros
    }
ko-import-partial-both =
    { $total ->
        [one] Progresso importado de { $done } de { $total } livro
       *[other] Progresso importado de { $done } de { $total } livros
    } e { $highlights-total ->
        [one] destaques de { $highlights-done } de { $highlights-total } livro
       *[other] destaques de { $highlights-done } de { $highlights-total } livros
    }
ko-import-empty = Nenhum progresso ou destaque do KOReader encontrado.
ko-import-empty-note = O KOReader guarda o progresso e os destaques de cada livro numa pasta .sdr junto ao livro.
ko-import-found-progress =
    { $count ->
        [one] Progresso do KOReader em { $count } livro:
       *[other] Progresso do KOReader em { $count } livros:
    }
ko-import-not-started =
    { $count ->
        [one] { "    " }{ $count } por iniciar no Verso
       *[other] { "    " }{ $count } por iniciar no Verso
    }
ko-import-newer-ko =
    { $count ->
        [one] { "    " }{ $count } mais recente no KOReader
       *[other] { "    " }{ $count } mais recentes no KOReader
    }
ko-import-newer-verso =
    { $count ->
        [one] { "    " }{ $count } mais recente no Verso
       *[other] { "    " }{ $count } mais recentes no Verso
    }
ko-import-up-to-date =
    { $count ->
        [one] { "    " }{ $count } já atualizado
       *[other] { "    " }{ $count } já atualizados
    }
ko-import-open-skipped =
    { $count ->
        [one] { "    " }{ $count } aberto (ignorado)
       *[other] { "    " }{ $count } abertos (ignorados)
    }
ko-import-finished-only =
    { $count ->
        [one] { "    " }{ $count } terminado
       *[other] { "    " }{ $count } terminados
    }
ko-import-dnf-only =
    { $count ->
        [one] { "    " }{ $count } abandonado
       *[other] { "    " }{ $count } abandonados
    }
ko-import-finished-and-dnf = { "    " }{ $finished } terminados, { $dnf } abandonados
ko-import-hl-count =
    { $count ->
        [one] { $count } destaque
       *[other] { $count } destaques
    }
ko-import-note-count =
    { $count ->
        [one] { $count } nota
       *[other] { $count } notas
    }
ko-import-bm-count =
    { $count ->
        [one] { $count } marcador
       *[other] { $count } marcadores
    }
ko-import-with-highlights =
    { $books ->
        [one] { $books } livro com destaques: { $kinds }
       *[other] { $books } livros com destaques: { $kinds }
    }
ko-import-unreadable =
    { $count ->
        [one] Não lido ({ $count }): { $names }
       *[other] Não lidos ({ $count }): { $names }
    }
ko-import-unreadable-more =
    { $count ->
        [one] Não lido ({ $count }): { $names } (+{ $more })
       *[other] Não lidos ({ $count }): { $names } (+{ $more })
    }
ko-import-note-up-to-date = Nada para importar: o Verso já tem tudo.
ko-import-note-one-way = Só de leitura; os ficheiros do KOReader não mudam.

## Updates, Rollback & What's New

update-blocked = Inicie o Verso normalmente para instalar atualizações.
update-action = Atualizar
update-later = Mais tarde
update-skip = Ignorar esta versão
update-no-notes = Sem notas para esta versão.
update-meta-line = Transferência de { $size } · lançada em { $date }
update-meta-two-lines =
    Transferência de { $size }
    Lançada em { $date }
update-whats-new = Novidades
update-title = Atualizar
downloads-title = Transferências
update-installing-module = A instalar { $name }
update-removing-module = A remover { $name }
update-waiting-check = A aguardar a conclusão da verificação…
update-refused-title = Não foi possível reiniciar
update-refused-body = O Verso não conseguiu guardar o estado de leitura. A atualização está transferida e será instalada ao tentar novamente.
update-preparing = A preparar…
update-downloading-progress = A transferir… { $done } de { $total }
update-checking-files = A verificar os ficheiros transferidos…
update-updating = A atualizar…
update-restarting = A reiniciar…
update-restarts-soon = O Verso vai reiniciar dentro de instantes.
update-to-version = Atualizar para { $version }
update-note-unchanged = Nada foi alterado: o Verso { $version } continua instalado.
update-note-kept = Os seus livros, definições e posições de leitura mantêm-se intactos.
update-note-restarts = O Verso reinicia automaticamente após a transferência. Os seus livros, definições e posições mantêm-se intactos.
go-back-title = Voltar ao Verso { $version }?
go-back-confirm = Voltar atrás
go-back-message = O Verso reinicia com a versão { $previous } e não voltará a propor a { $current }. Os seus livros, definições e posições de leitura mantêm-se intactos.
go-back-going = A voltar atrás…
rollback-reason-exit = Parou com o erro { $code } ao iniciar.
rollback-reason-abort = Parou com um erro interno ao iniciar.
rollback-reason-signal = Fechou inesperadamente ao iniciar (sinal { $signal }).
rollback-reason-hang = Não abriu em dois minutos.
rollback-reason-interrupted = Foi interrompido duas vezes ao iniciar, por exemplo por um reinício.
rollback-reason-install = Não foi possível colocar os ficheiros no lugar.
rollback-reason-other = O iniciador indicou o motivo “{ $reason }”.
rollback-new-version = a nova versão
rollback-previous-version = a versão anterior
rollback-download-undone = Transferência anulada
rollback-module-requested = A alteração às transferências foi anulada, como pediu. A versão { $version } continua instalada.
rollback-module-failed = O Verso não iniciou após alterar as transferências, pelo que a alteração foi anulada. A versão { $version } continua instalada.
rollback-title-previous = De volta à versão anterior
rollback-title-version = De volta ao Verso { $version }
rollback-summary-requested = O Verso voltou à versão { $version }, como pediu.
rollback-summary-failed = Não foi possível iniciar { $from }, pelo que o Verso voltou para { $to }.
rollback-wont-offer-again = Não voltará a propor a versão { $version }.
whats-new-from = Desde o Verso { $version }
whats-new-updated-title = Atualizado para o Verso { $version }
whats-new-title = Novidades no Verso { $version }

## Settings: Top-Level, Pages & Shared

settings-title = Definições
settings-search-placeholder = Procurar definições
settings-no-match = Nenhuma definição encontrada
settings-save-failed = Não foi possível guardar { $what }
settings-summary-lookup = Traduzir: { $translate }
settings-summary-help = Configuração, relatórios e Acerca
settings-summary-about = Modelo, memória, armazenamento e CPU
settings-page-about = Acerca deste { $device }
settings-page-reading = Leitura
settings-page-display = Ecrã
settings-page-library = Biblioteca
settings-page-lookup = Dicionários e tradução
settings-page-wifi = Wi-Fi e transferência
settings-page-updates = Atualizações e transferências
settings-page-help = Ajuda
settings-page-advanced = Avançado
settings-page-dark-mode = Modo escuro
settings-page-sleep-screen = Ecrã de suspensão
settings-page-sleep-options = Imagens
settings-page-sleep-picture = Imagem de suspensão
settings-page-language = Idioma
settings-page-translate = Traduzir
settings-page-library-folders = Pastas da biblioteca
settings-page-home = Início
settings-page-covers = Capas
settings-page-progress-bars = Barras de progresso
settings-page-top-drawer = Menu superior
settings-page-keyboard-layouts = Teclados
settings-page-text = Texto
settings-page-page-layout = Paginação
settings-page-pages = Páginas
settings-page-tap-zones = Zonas de toque
settings-page-highlights = Destaques
settings-page-text-files = Texto (.txt)
settings-page-interface = Interface
settings-page-interface-font = Tipo de letra da interface
settings-page-progress-sync = Sincronização
settings-page-sync-server = Servidor
settings-page-sync-options = Opções de sincronização
settings-page-refresh = Refrescamento completo
settings-short-lookup = Dicionários
settings-short-updates = Atualizações
settings-short-about = Acerca
settings-short-keyboard-layouts = Teclados
settings-short-sync-options = Opções de sincronização
settings-kw-display = ecrã, exibição, orientação
settings-kw-library = livros, localização, pastas
settings-kw-lookup = consulta, definições, dicionários, traduzir
settings-kw-wifi = sem fios, rede, transferência
settings-kw-updates = versão, atualizar, atualizações
settings-kw-help = ajuda, suporte, erro, relatório
settings-kw-dark-mode = noite, inverter, escuro
settings-kw-sleep-screen = protetor de ecrã, fundo, capa, suspensão
settings-kw-sleep-options = protetor de ecrã, fundo, ordem, ajustar, imagens, aleatório, selecionada
settings-kw-sleep-picture = protetor de ecrã, fundo, imagem, foto, selecionada, fixa, única
settings-kw-language = idioma, língua, português, inglês, interface
settings-kw-translate = deepl, google, traduzir, tradução
settings-kw-top-drawer = atalhos, definições rápidas, menu superior
settings-kw-home = recentes, estatísticas, leitura, começar a ler
settings-kw-covers = miniaturas, números, esticar, proporção, margens
settings-kw-progress-bars = leitura, percentagem, pontos
settings-kw-keyboard-layouts = escrita, idioma, teclado, disposição
settings-kw-text = letra, tipo de letra, tamanho, espessura, negrito, entrelinha, espaço entre palavras, contraste, alinhamento, justificar, parágrafos, avanço, hifenização, estilos do livro, css, tipografia
settings-kw-page-layout = margens, barras, barra superior, barra inferior, cabeçalho, rodapé, linha de progresso, marcas de capítulo, barra de estado
settings-kw-pages = números de página, página do livro, editora, páginas reais, numeração, notas de rodapé, notas de fim, notas
settings-kw-tap-zones = toque, virar páginas, canhoto, metades, marcador, rtl, árabe, hebraico, direita para esquerda
settings-kw-highlights = sublinhado, rasurado, riscado, destaques, realces
settings-kw-text-files = txt, texto simples, readme
settings-kw-interface = aspeto, idioma, interface
settings-kw-interface-font = tipo de letra, interface, menus, inter
settings-kw-progress-sync = sincronizar, sincronização, bookorbit, koreader, crosspoint, servidor, kosync, posição
settings-kw-sync-server = sincronizar, bookorbit, koreader, crosspoint, kosync, endereço, início de sessão, palavra-passe, detalhes, título, metadados
settings-kw-sync-options = sincronizar, abrir, acordar, intervalo, wi-fi, bateria, corresponder
settings-kw-refresh = sombras, piscar, refrescar, refrescamento, e-ink
settings-kw-about = dispositivo, sistema, modelo, memória, ram, armazenamento, cpu, firmware, tempo ligado, monitor, versão
settings-what-auto-rotate = a rotação automática
settings-what-auto-wifi = Wi-Fi automático
settings-what-corner-tap = o toque no canto
settings-what-reading-mark = a marca de leitura
settings-what-dark-mode = modo escuro
settings-what-deepl-key = Chave API DeepL
settings-what-drawer-tiles = Atalhos do menu superior
settings-what-exit-confirm = confirmação de saída
settings-what-folder-previews = pré-visualização de pastas
settings-what-hanging = pontuação saliente
settings-what-highlight-colour = a cor de destaque
settings-what-highlight-style = o estilo de destaque
settings-what-home = Início
settings-what-interface-font = o tipo de letra da interface
settings-what-keyboard-layouts = os teclados
settings-what-kindle-store = a definição da Loja Kindle
settings-what-koreader = Progresso do KOReader
settings-what-language = o idioma
settings-what-notes-progress = notas excluídas
settings-what-orientation = a orientação
settings-what-page-animation = a animação de página
settings-what-page-buttons = os botões de página
settings-what-double-tap = o duplo toque
settings-what-page-layout = o esquema da página
settings-what-page-chars = carateres por página
settings-what-page-numbers = numeração de páginas
settings-what-page-refresh = o refrescamento de página
settings-what-screen-refresh = o refrescamento de menus
settings-what-progress-bars = as barras de progresso
settings-what-progress-sync = sincronização
settings-what-provider = o fornecedor de tradução
settings-what-rtl-turns = viragem RTL
settings-what-series-numbers = números de série
settings-what-settings = as definições
settings-what-skip-hidden = saltar secções ocultas
settings-what-sleep-screen = o ecrã de suspensão
settings-what-stretch-covers = esticar capas
settings-what-sync-address = o endereço de sincronização
settings-what-sync-options = opções de sincronização
settings-what-sync-password = a palavra-passe de sincronização
settings-what-sync-server = o servidor de sincronização
settings-what-sync-username = o utilizador de sincronização
settings-what-tap-zones = as zonas de toque
settings-what-transfer-code = o código de transferência
settings-what-text = as definições de texto
settings-what-text-files = os ficheiros de texto
settings-what-prelayout = a paginação em segundo plano
settings-what-text-shaping = a formatação de texto
settings-what-update-checks = as verificações de atualizações

## Settings: About

about-note-off = As leituras são feitas ao abrir a página.
about-note-3s = Relê a cada 3 segundos. As leituras incluem esse custo.
about-interval-3s = 3s
about-model = Modelo
about-firmware = Firmware
about-uptime = Tempo ativo
about-ram-pair = { $avail } / { $total } MB
about-ram-pair-est = { $avail } / { $total } MB (est.)
about-ram-free-total = RAM livre / total
about-verso-ram = RAM do Verso
about-storage-free-total = Espaço livre / total
about-system-cpu = CPU do sistema
about-verso-cpu = CPU do Verso
about-load = Carga
about-mib = { $value } MB
about-uptime-under-min = <1m
about-uptime-min = { $minutes }m
about-uptime-hours-min = { $hours }h { $minutes }m
about-uptime-days-hours = { $days }d { $hours }h
about-storage-gb = { $free } / { $total } GB
about-storage-mb = { $free } / { $total } MB
about-device = Dispositivo
about-resources = Recursos
about-auto-refresh = Atualização automática
about-refresh = Atualizar
about-refresh-search = Atualizar info. do sistema
about-kw-device = modelo, firmware, versão, tempo ligado
about-kw-resources = memória, ram, armazenamento, cpu, carga
about-kw-interval = direto, intervalo, atualização
about-kw-refresh = atualizar, reler

## Settings: Advanced

advanced-shaping-full = Completa
advanced-shaping-light = Luz
advanced-shaping-full-note = HarfBuzz com ligaduras como “fi” e “Th” e suporte completo para escritas como árabe ou hindi. Mais lento a paginar livros.
advanced-shaping-light-note = HarfBuzz com kerning sem ligaduras; pagina livros 10–30% mais depressa, usando Completa automaticamente para árabe, hebraico e outras escritas complexas. Predefinido.
advanced-shaping-freetype-note = Mais simples e rápida, mas sem ligaduras e com espaçamento menos fino.
advanced-summary-shaping = formatação { $shaping }
advanced-summary-hanging = pontuação saliente
advanced-summary-confirm-exit = confirmação de saída
advanced-summary-kindle-store-kept = Loja Kindle ativa
advanced-summary-developer = modo de programador
advanced-shaping = Formatação de texto
advanced-hanging = Pontuação saliente
advanced-hanging-note = A pontuação no fim da linha avança para a margem.
advanced-next-book = Ambos aplicam-se no próximo livro que abrir.
advanced-prelayout = Paginação em segundo plano
advanced-prelayout-auto = Automático
advanced-prelayout-charging = Apenas a carregar
advanced-prelayout-note = Prepara livros em repouso para abrirem mais depressa.
advanced-kw-prelayout = bateria, carregar, preparar livros, cache, desempenho
advanced-confirm-exit = Confirmar antes de sair
advanced-confirm-exit-note = Perguntar antes de fechar o Verso e se deve parar o SSH caso esteja ativo.
advanced-kindle-store = Parar a Loja Kindle
advanced-kindle-store-note = Liberta cerca de 10 MB enquanto o Verso corre. Aplica-se na próxima vez que abrir o Verso.
advanced-developer = Programador
advanced-kw-shaping = ligaduras, escritas, tipos de letra
advanced-kw-hanging = tipografia, margem
advanced-kw-confirm-exit = sair, fechar, ssh
advanced-kw-kindle-store = memória, ram, amazon, stored, serviços
advanced-kw-developer = depuração, programador

## Settings: Dark Mode & Display & Interface

dark-preset-fewer-flashes = Sem piscar
dark-preset-fewer-flashes-note = O modo escuro nunca pisca. Podem acumular-se sombras.
dark-preset-balanced = Equilibrado
dark-preset-balanced-note = Pisca como no modo claro e apenas nas áreas alteradas. Predefinido.
dark-preset-less-ghosting = Menos sombras
dark-preset-less-ghosting-note = Pisca a cada 12 páginas, capítulos e imagens. Menos sombras.
dark-preset-custom = Personalizado
dark-preset-custom-note = Combinação personalizada. Toque numa predefinição para repor.
dark-use = Usar modo escuro
dark-preset = Predefinição
dark-preset-search = Predefinição de modo escuro
dark-full-refresh = Refrescamento completo
dark-refresh-as-light = Como claro
dark-refresh-every-6 = 6 pág.
dark-refresh-every-12 = 12 pág.
dark-refresh-every-24 = 24 pág.
dark-refresh-never = Nunca
dark-full-refresh-search = Refrescamento completo em modo escuro
dark-chapter-flash = Refrescar início de capítulo
dark-chapter-flash-search = Refrescar início de capítulo no modo escuro
dark-pictures = Imagens e capas
dark-pictures-no-flash = Sem piscar
dark-pictures-changed = Área alterada
dark-pictures-full = Ecrã inteiro
dark-pictures-search = Imagens e capas no modo escuro
dark-kw-use = noite, escuro
dark-kw-refresh = sombras, piscar, refrescar, refrescamento, atualização
dark-kw-pictures = piscar, imagens
display-auto-rotate-portrait = Rotação automática na vertical
display-auto-rotate-landscape = Rotação automática na horizontal
display-summary-no-refresh = sem refrescamento completo
display-summary-refresh-every-page = refrescamento completo a cada página
display-summary-refresh-every-pages =
    { $count ->
        [one] refrescamento completo a cada { $count } página
       *[other] refrescamento completo a cada { $count } páginas
    }
display-summary-dark = modo escuro
display-orientation = Orientação
display-auto-rotate-note = Vertical e Horizontal mantêm essa forma e só rodam ao contrário.
display-refresh-every-page = Todas
display-full-refresh-note = Limpa sombras. Os capítulos e imagens refrescam sempre.
refresh-pages = Páginas do livro
refresh-pages-search = Refrescamento completo das páginas do livro
refresh-screens = Menus e biblioteca
refresh-screens-search = Refrescamento completo de menus e biblioteca
refresh-screens-note = Conta cada ecrã que abre ou fecha e cada página de uma lista. As capas da biblioteca já refrescam.
refresh-every-screen = Todos
refresh-every-3 = Cada 3
refresh-summary-screens =
    { $count ->
        [one] menus em cada ecrã
       *[other] menus a cada { $count } ecrãs
    }
display-page-animation = Animação de página
display-page-animation-note = Um deslize na página ao virar.
display-kw-orientation = rodar, rotação, horizontal, vertical
display-kw-auto-rotate = sensor, orientação, vertical, horizontal, bloquear
display-kw-flash = sombras, piscar, refrescar, refrescamento
display-kw-animation = animação, deslizar, virar página
interface-font-not-found = { $font } não encontrado, a usar Inter
interface-page-sub = Tipo de letra, Modo escuro, Menu superior, Teclados e Idioma
interface-kw-keyboard = idioma, escrita, português, russo, dinamarquês
keyboard-kw-layout = teclado, disposição, idioma
keyboard-layouts-note = Com mais do que um ativo, a tecla globo alterna entre eles.

## Settings: Drawer, Help, Library, Lookup & Text Files

drawer-tile-wifi-note = Ligar ou desligar o Wi-Fi
drawer-tile-bluetooth-note = Ligar ou desligar o Bluetooth
drawer-tile-ssh-note = Acesso remoto por terminal
drawer-tile-dark-note = Ligar ou desligar o modo escuro
drawer-tile-orientation-note = Rodar o ecrã
drawer-tile-refresh-note = Limpar sombras do ecrã
drawer-tile-transfer-note = Livros e ficheiros num navegador
drawer-tile-opds-note = Navegar e transferir livros por OPDS
drawer-tile-settings-note = Todas as opções
drawer-tile-sleep-note = Suspender ecrã
drawer-tile-exit-note = Voltar ao ecrã inicial do { $device }
drawer-tile-report-note = Guardar relatório de diagnóstico
drawer-tile-page-animation-note = Ligar ou desligar a animação
drawer-tile-swap-buttons-note = Inverte os botões de página
drawer-tile-sync-note = Sincronizar a posição de leitura agora
drawer-tile-screenshot-note =
    { $count ->
        [one] Toque para capturar após { $count } segundo
       *[other] Toque para capturar após { $count } segundos
    }
drawer-tile-about-note = Dispositivo, memória, armazenamento e CPU
drawer-tiles-count =
    { $count ->
        [one] { $count } atalho
       *[other] { $count } atalhos
    }
drawer-shown-count = { $shown } de { $max }
drawer-shown = Mostrados
drawer-more-tiles = Mais atalhos
drawer-always-last = Sempre no fim
drawer-full = Até 12 atalhos. Desative um primeiro.
help-create-report = Criar relatório de diagnóstico
help-creating-report = A criar relatório…
help-open-guide = Guia do utilizador
help-open-guide-note = O manual do Verso para esta versão: instalação, leitura, biblioteca, dicionários e definições. Está em inglês.
help-kw-guide = manual, guia, instruções
help-run-setup = Executar configuração novamente
help-run-setup-note = Mostra novamente o assistente inicial: pastas, virar páginas e KOReader.
help-create-report-note = Ficheiro de texto com versão, definições e registo recente (sem nomes de livros).
help-kw-setup = primeira vez, boas-vindas, configuração
help-kw-report = erro, registo, opinião, suporte
user-guide-title = Guia do utilizador do Verso
library-preview-stack = Pilha
library-preview-latest = Recentes
library-preview-icon = Ícone
library-preview-covers-note = Quatro capas em grelha, as mais recentes primeiro.
library-preview-stack-note = Três capas empilhadas, a mais recente à frente.
library-preview-latest-note = Capa do livro lido mais recentemente.
library-preview-icon-note = Ícone de pasta e número de livros.
library-folders-note = O Verso mostra livros EPUB, PDF, FB2, BD, Markdown e texto das pastas ativas aqui e das suas subpastas. Desativar uma mantém os livros e o progresso no { $device }.
library-folders-count =
    { $count ->
        [one] { $count } pasta
       *[other] { $count } pastas
    }
library-covers-grids = Grelha de capas
library-covers-stacked = Capas empilhadas
library-covers-latest = Capas recentes
library-covers-icons = Ícones de pasta
library-summary-grids = grelha de capas
library-summary-stacked = capas empilhadas
library-summary-latest = capas recentes
library-summary-icons = ícones de pasta
library-covers-stretched = esticadas
library-covers-series = números de série
library-koreader-import = Importar do KOReader
library-kw-folders = livros, localização, adicionar pasta
library-kw-text-files = txt, texto simples
library-kw-home = recentes, estatísticas, leitura
library-kw-covers = miniaturas, números, esticar, proporção, margens
library-kw-koreader = progresso, posições, koreader
home-recent-books-summary = livros recentes
home-reading-stats-summary = estatísticas de leitura
home-continue-only = Apenas continuar a ler
home-recent-books = Livros recentes
home-recent-books-note = Mostra livros abertos recentemente ou por ler.
home-reading-stats = Estatísticas de leitura
home-reading-stats-note = Mostra o cartão de estatísticas no fundo do Início. O tempo continua a ser registado.
home-kw-recent = começar a ler, estante, capas
home-kw-stats = estatísticas, tempo, sequência, cartão
covers-folder-previews = Pré-visualização de pastas
covers-stretch = Esticar capas para preencher
covers-stretch-note = Preenche a moldura da capa sem margens.
covers-series-badges = Números de série nas capas
covers-series-badges-note = A partir dos metadados de série de cada livro.
covers-kw-previews = miniaturas, pré-visualização
covers-kw-stretch = proporção, margens, bordas, ajustar
covers-kw-series = números, etiquetas, série
progress-style-solid = Sólida
progress-style-dotted = Pontilhada
progress-by-length = por tamanho
progress-style = Estilo
progress-style-search = Estilo da barra de progresso
progress-length = Comprimento proporcional ao livro
progress-length-note = Livros maiores têm barras mais longas.
progress-kw-style = leitura, percentagem, pontos
progress-kw-length = tamanho, comprimento, páginas
folders-add = Adicionar pasta
lookup-dictionaries = Dicionários
lookup-page-sub = Dicionários, Obter dicionários e Traduzir
lookup-dictionaries-sub = Conjuntos StarDict, ordem e pastas
lookup-get-dictionaries = Obter dicionários
lookup-get-dictionaries-sub = Dicionários gratuitos para transferir
lookup-kw-dictionaries = stardict, consulta, definições, palavras, idiomas
lookup-kw-get-dictionaries = transferir, instalar, wikcionário, sinónimos
text-files-any-size = Qualquer tamanho
text-files-over-kb = Mais de { $kb } KB
text-files-min-heading = Tamanho mínimo em KB
text-files-min-placeholder = Tamanho em KB
text-files-range-error = Introduza 0 a 100 000
text-files-show = Mostrar ficheiros de texto
text-files-kb = { $kb } KB
text-files-min-size = Tamanho mínimo
text-files-note = O Verso mostra ficheiros .txt com pelo menos este tamanho. README, LICENSE e semelhantes ficam ocultos. 0 mostra todos.
text-files-kw-show = txt, texto simples
text-files-kw-min = txt, kb, pequeno, readme

## Settings: Reading, Page Layout, Text, Tap Zones, Highlights

page-layout-top-bottom = Barras superior e inferior
page-layout-top = Barra superior
page-layout-bottom = Barra inferior
page-layout-progress-only = Apenas linha de progresso
page-layout-none = Sem barras
zones-standard = Padrão
zones-left-handed = Canhoto
zones-halves = Metades
zones-standard-note = Toque à esquerda para recuar e noutro ponto para avançar.
zones-left-handed-note = Toque à direita para recuar e noutro ponto para avançar.
zones-halves-note = Toque na metade esquerda para recuar e na direita para avançar.
zones-swipe-tail = Deslizar para a esquerda ou direita também vira páginas. Toque no centro para o Menu de leitura.
zones-rtl-turned-off = viragem RTL desligada
zones-summary-corner = toque no canto para marcar desligado
zones-summary-mark = marca de leitura desligada
zones-label = Zonas de toque
zones-corner = Toque no canto superior direito para marcar
zones-reading-mark = Manter premido na margem para marcar linha
zones-rtl = Inverter viragem em livros RTL
zones-rtl-note = Em árabe, hebraico e outros livros da direita para a esquerda, toques, deslizes, animação, barra de progresso e deslizador funcionam da direita para a esquerda.
zones-kw-label = toque, virar páginas, canhoto
zones-kw-corner = remover marcador
zones-kw-reading-mark = marca de leitura, ponto, onde parei
zones-kw-rtl = rtl, árabe, hebraico, direita para esquerda, direção
tap-zone-back = Voltar
tap-zone-next = Seguinte
tap-zone-menu = Menu
pages-screen = Páginas do ecrã
pages-book = Páginas do livro
pages-summary-notes-out = notas excluídas
pages-summary-notes-skipped = notas saltadas
pages-numbers = Numeração de páginas
pages-numbers-note = Usados no Índice, no Menu de leitura e nas listas de destaques e resultados de pesquisa. As páginas do livro são as da editora quando existem.
pages-hide-notes = Excluir notas do progresso
pages-hide-notes-note = Para livros com notas marcadas; o Índice define por livro.
pages-skip-hidden = Saltar secções ocultas ao virar páginas
pages-skip-hidden-note = Virar páginas no texto principal salta as notas excluídas.
pages-chars = Carateres por página
pages-chars-note = Quantos carateres formam uma página gerada num livro sem numeração da editora.
pages-kw-chars = gerado, carateres, página do livro, páginas estáveis
pages-kw-numbers = página do livro, editora, páginas reais, numeração
pages-kw-hide-notes = notas de rodapé, notas de fim, ocultas, não linear, percentagem
pages-kw-skip-hidden = notas de rodapé, notas de fim, notas, não linear, virar páginas
reading-summary-zones = zonas { $zone }
reading-summary-font = { $font } { $size } pt
reading-summary-koreader = Verificar KOReader
reading-summary-sync = sincronização
reading-swap-buttons = Trocar botões de página
reading-swap-buttons-note = Cada botão vira para o lado oposto.
reading-double-tap = Duplo toque para virar páginas
reading-double-tap-note = Dê dois toques atrás ou na lateral do Kindle para avançar de página.
reading-koreader = Verificar progresso do KOReader
reading-koreader-note = Ao abrir um livro, propor a posição mais recente do KOReader.
reading-kw-sync = bookorbit, servidor, posição, sincronizar
reading-kw-swap = inverter, botões, teclas
reading-kw-double-tap = toque, atrás, moldura, gesto, página seguinte
reading-kw-koreader = sincronizar, posição, koreader
highlights-style = Estilo
highlights-colour = Cor
highlights-note-colour = Destacar guarda novos destaques com este estilo e cor. Escolher um estilo ou cor nos detalhes de um destaque, ou manter premido Destacar, também os altera aqui.
highlights-note-mono = Destacar guarda novos destaques com este estilo. Escolher um estilo nos detalhes de um destaque, ou manter premido Destacar, também o altera aqui.
highlights-kw-style = sublinhado, rasurado, riscado
highlights-kw-colour = cor
text-summary = { $font } · { $size } pt
text-applies-all-books = Aplica-se a todos os livros
text-sample-1 = O mar estendia-se sereno e pálido sob a primeira luz da manhã, enquanto uma fila de gaivotas rodopiava devagar sobre o molhe do porto.
text-sample-2 = Dobrou a carta duas vezes, guardou-a entre as páginas e seguiu pelo trilho da falésia antes de o nevoeiro levantar.

## Settings: Sleep Screen

sleep-show-book-cover = Capa do livro
sleep-show-pictures = Imagens
sleep-show-cover-while-reading = Capa a ler
sleep-order-shuffle = Aleatório
sleep-order-in-order = Por ordem
sleep-order-selected = Selecionada
sleep-fit-fill = Preencher
sleep-fit-fit = Ajustar
sleep-bg-transparent = Transparente
sleep-bg-white = Branco
sleep-bg-black = Preto
sleep-cover-note = A capa do livro que está a ler ou leu por último. Para usar as suas imagens, escolha Imagens.
sleep-summary-cover-fill = capa preenchida
sleep-summary-cover-on-white = branco atrás
sleep-folder-note = Coloque imagens PNG ou JPEG em verso/sleep por USB, ou em Transferir Wi-Fi → Ficheiros → Imagens de suspensão.
sleep-subfolders-note = Imagens em subpastas de verso/sleep não são usadas.
sleep-show = Mostrar
sleep-show-search = O ecrã de suspensão mostra
sleep-cover-fill = Preencher o ecrã com a capa
sleep-cover-fill-search = A capa de suspensão preenche o ecrã
sleep-cover-background = Fundo da capa
sleep-cover-background-search = Fundo da capa de suspensão
sleep-order = Ordem
sleep-order-search = Ordem das imagens
sleep-picture = Imagem
sleep-none = Nenhuma
sleep-picture-empty = Ainda sem imagens prontas. { $folder }
sleep-fit = Ajustar
sleep-fit-search = Ajuste da imagem
sleep-background = Fundo
sleep-background-search = Fundo da imagem
sleep-background-note = Vê-se nas partes transparentes das imagens e nas barras de Ajustar. Transparente mostra o ecrã onde ficou.
# $folder is sleep-folder-note.
sleep-pictures-note =
    { $ready ->
        [0] Sem imagens prontas: mostra a capa do livro
        [one] { $ready } imagem pronta
       *[other] { $ready } imagens prontas
    }. { $folder }
sleep-pictures-note-skipped =
    { $ready ->
        [0] Sem imagens prontas: mostra a capa do livro
        [one] { $ready } imagem pronta
       *[other] { $ready } imagens prontas
    }, { $skipped } ignoradas. { $folder }
sleep-kw-show = protetor de ecrã, fundo, capa, imagens
sleep-kw-cover-fill = protetor de ecrã, cortar, zoom, escala, barras, ajustar
sleep-kw-cover-background = protetor de ecrã, branco, preto, barras
sleep-kw-order = protetor de ecrã, aleatório, baralhar, única, fixa
sleep-kw-fit = protetor de ecrã, cortar, escala, ajustar
sleep-kw-background = protetor de ecrã, transparente, sobreposição, branco, preto

## Settings: Translate, Updates, Wi-Fi & Progress Sync

translate-summary-deepl-tier = DeepL ({ $tier })
translate-summary-deepl-no-key = DeepL (sem chave)
translate-note-google = O Google Tradutor funciona de imediato sem configuração.
translate-note-google-with-key = O Google Tradutor está ativo. A sua chave DeepL { $tier } guardada mantém-se caso volte a mudar.
translate-note-deepl-with-key = A usar a sua chave API DeepL { $tier } guardada. Idiomas não suportados pelo DeepL recorrem ao Google Tradutor.
translate-note-deepl-no-key = Sem chave API DeepL guardada — a usar o Google Tradutor até adicionar uma. Cole-a em Transferir Wi-Fi → Traduzir.
translate-enter-key = Introduza a chave API DeepL
translate-deepl-key = Chave API DeepL
translate-type-key = Escrever chave
translate-key-saved = Chave API DeepL guardada
translate-enter-api-key = Introduza uma chave API
translate-provider = Fornecedor
translate-provider-search = Fornecedor de tradução
translate-remove-key = Remover chave
translate-remove-key-search = Remover chave DeepL
translate-wifi-transfer = Transferir Wi-Fi
translate-key-removed = Chave API DeepL removida
translate-kw-provider = deepl, google
translate-kw-key = chave, token
translate-kw-transfer = colar, chave
updates-summary-available = Verso { $version } disponível
updates-summary-auto = procura automaticamente
updates-summary-manual = procura quando pedir
updates-button = Atualizar
updates-card-download = Transferência de { $size }
updates-card-download-skipped = Transferência de { $size } · Ignorada
updates-card-download-checked = Transferência de { $size } · Verificada { $when }
updates-dev-on = Modo de programador ligado
updates-dev-off = Modo de programador desligado
updates-dev-off-restart = Modo de programador desligado. Reinicie o { $device } para voltar a suspender.
updates-install-search = Instalar atualização
updates-version = Versão
updates-check = Procurar atualizações
updates-whats-new = Novidades
updates-auto-off = Desligado. O Verso só procura quando pedir.
updates-auto-dev = Desligado em versões de desenvolvimento.
updates-auto-every = A cada { $hours } horas, ao iniciar ou acordar com Wi-Fi ligado.
updates-auto-check = Procurar automaticamente
updates-auto-check-search = Procurar atualizações automaticamente
updates-go-back = Voltar para { $version }
updates-downloads = Transferências
updates-installed-version = Instalado: Verso { $version }
updates-kw-version = acerca, compilação, versão
updates-kw-check = atualizar, nova versão
updates-kw-whats-new = notas de versão, novidades, alterações
updates-kw-go-back = reverter, versão anterior, downgrade
wifi-summary-on = ligado
wifi-summary-off = desligado
wifi-summary-auto = automático
wifi-note-turning-on = A ligar…
wifi-note-turning-off = A desligar…
wifi-note-checking = A verificar o Wi-Fi…
wifi-note-manual-until-sleep = Ligado até o { $device } suspender, depois Auto.
wifi-note-auto-on = Auto. Ligado enquanto for necessário.
wifi-note-auto-off = Auto. Desligado até ser necessário.
wifi-note-on-ssh = Ligado. Desligar o Wi-Fi também para o SSH.
wifi-note-on-saved = Ligado. Usa redes guardadas nas definições do { $device }.
wifi-note-off = Desligado. Ligue para usar uma rede Wi-Fi guardada.
wifi-note-unknown = Não foi possível ler o estado do Wi-Fi. Reabra as Definições.
wifi-auto-note-available = Liga o Wi-Fi quando necessário e desliga-o 3 minutos depois.
wifi-auto-note-later = Começa da próxima vez que abrir o Verso.
wifi-auto-label = Wi-Fi automático
wifi-transfer = Transferir Wi-Fi
wifi-transfer-code-label = Pedir código
wifi-transfer-code-note = Quando desligado, qualquer pessoa na mesma rede Wi-Fi pode abrir Transferir Wi-Fi. Desligue apenas numa rede de confiança.
wifi-section-developers = Para programadores
wifi-ssh-label = Servidor SSH
wifi-kw-wifi = sem fios, rede, internet
wifi-kw-auto = sem fios, rede, automático
wifi-kw-transfer = carregar, enviar, computador, navegador
wifi-kw-code = código, pin, palavra-passe, emparelhar, início de sessão
wifi-kw-ssh = terminal, remoto, programadores
ssh-note-starting = A iniciar…
ssh-note-stopping = A parar…
ssh-note-port-keys = Porta { $port }, apenas autenticação por chave
ssh-note-host-ip =
    ssh -p { $port } root@{ $host }.local
    ou root@{ $ip }. Continua ativo após fechar o Verso. Desligue para poupar bateria.
ssh-note-ip =
    ssh -p { $port } root@{ $ip }
    Continua ativo após fechar o Verso. Desligue para poupar bateria.
ssh-note-waiting-wifi = Ligado. A aguardar ligação Wi-Fi…
ssh-note-no-wifi-connection = Ligado, mas o Wi-Fi não ligou. Verifique a rede nas definições do { $device }.
ssh-note-no-network = Ligado, mas sem rede. Ligue o Wi-Fi para estabelecer ligação.
sync-dir-auto = Automático
sync-dir-manual = Manual
sync-preset-other = Outro
sync-summary-check-only = { $server } · só verificar
sync-summary-send-only = { $server } · só enviar
sync-summary-manual = { $server } · Manual
sync-ago-just-now = agora mesmo
sync-ago-minutes =
    { $count ->
        [one] há { $count } min
       *[other] há { $count } min
    }
sync-ago-hours =
    { $count ->
        [one] há { $count } hora
       *[other] há { $count } horas
    }
sync-ago-earlier = antes
sync-note-wrong-login = Utilizador ou palavra-passe incorretos. A sincronização automática aguarda até alterar o início de sessão.
sync-note-synced = Sincronizado { $when }.
sync-note-unreachable = Não foi possível contactar o servidor. Tentativa { $when }.
sync-note-error = { $error }. Tentativa { $when }.
sync-note-idle = Envia posições pendentes e verifica o livro aberto.
sync-now = Sincronizar agora
sync-label = Sincronizar
sync-search = Sincronização
sync-off-note = Continue onde parou noutro dispositivo através de um servidor BookOrbit ou KOReader.
sync-check-server = Verificar o servidor
sync-send-position = Enviar a minha posição
# The row on Progress sync that opens Sync options; a short form of its title.
sync-options-row = Opções de sincronização
sync-kw-sync = sincronizar, posição, bookorbit, koreader, crosspoint, servidor
sync-kw-check = sincronizar, automático, manual, receber
sync-kw-send = sincronizar, automático, manual, enviar
sync-kw-actions = verificar, enviar
sync-http-warning = Este servidor não é encriptado: o início de sessão e as posições podem ser lidos na rede.
sync-koreader-note = Servidor público do KOReader. Crie a conta primeiro no KOReader.
sync-crosspoint-library-note = Crie primeiro uma conta na aplicação CrossPoint Sync ou no respetivo site. A aplicação oculta livros sem título ou nome de ficheiro por predefinição.
sync-server-login-missing = { $server } · início de sessão por definir
sync-username = Utilizador
sync-password = Palavra-passe
sync-test-connection = Testar ligação
sync-server-address-heading = Endereço do servidor
sync-enter-password = Introduza uma palavra-passe
sync-server-search = Servidor de sincronização
sync-not-set = Não definido
sync-address = Endereço
sync-address-search = Endereço do servidor de sincronização
sync-login = Utilizador e palavra-passe
sync-testing = A testar a ligação…
sync-test-ok = Ligado: o endereço e o início de sessão funcionam.
sync-test-unreachable = Não foi possível contactar o servidor.
sync-test-error = { $error }.
sync-test-idle = Verifica o endereço e o início de sessão sem sincronizar.
sync-connected-toast = Ligado
sync-server-kw-preset = bookorbit, koreader, crosspoint, kosync
sync-server-kw-address = servidor, url, endereço
sync-server-kw-login = início de sessão, conta, utilizador
sync-server-kw-test = verificar, início de sessão, testar
sync-send-details = Enviar detalhes do livro
sync-send-details-note = Envia o título, autor, idioma e nome de ficheiro de cada livro com a posição, para que o servidor o identifique.
sync-server-kw-details = sincronizar, metadados, título, autor, nome de ficheiro
sync-opt-minutes =
    { $count ->
        [one] { $count } min
       *[other] { $count } min
    }
sync-opt-never = Nunca
sync-opt-always = Sempre
sync-opt-open-only = só ao abrir
sync-opt-wake-only = só ao acordar
sync-opt-checks-off = verificações desligadas
sync-opt-no-reading-send = sem envio ao ler
sync-opt-every-min =
    { $count ->
        [one] a cada { $count } min
       *[other] a cada { $count } min
    }
sync-opt-wifi-never = Wi-Fi nunca
sync-opt-wifi-always = Wi-Fi sempre
sync-opt-default = Predefinido
sync-opt-check-open = Verificar ao abrir um livro
sync-opt-check-wake = Verificar quando o { $device } acorda
sync-opt-check-manual-note = Usado apenas com Verificar o servidor em Automático.
sync-opt-both-checks-off-note = Com ambos desligados, a verificação funciona como Manual (apenas Sincronizar agora).
sync-opt-send-reading = Enviar durante a leitura
sync-opt-send-every-note = Envia ao virar de página após este tempo. Fechar e suspender enviam sempre.
sync-opt-send-manual-note = Usado apenas com Enviar a minha posição em Automático.
sync-opt-turn-wifi = Ligar Wi-Fi para sincronizar
sync-opt-wifi-auto-note = Ao abrir, acordar ou fechar um livro, com esta bateria ou a carregar. Sincronizar agora liga sempre o Wi-Fi.
sync-opt-wifi-manual-note = Usado apenas com Wi-Fi automático (Definições → Wi-Fi e transferência).
sync-opt-kw-check-open = sincronizar, verificar, abrir, livro
sync-opt-kw-check-wake = sincronizar, verificar, acordar, suspender
sync-opt-kw-send-every = sincronizar, enviar, intervalo, leitura, minutos
sync-opt-kw-wifi = sincronizar, sem fios, bateria
sync-opt-match = Corresponder livros por
sync-opt-match-contents = Conteúdo
sync-opt-match-filename = Nome de ficheiro
sync-opt-match-note = Use o mesmo método que nos outros dispositivos.
sync-opt-by-filename = por nome de ficheiro
sync-opt-kw-match = sincronizar, corresponder, documento, binário, ficheiro, calibre

## Dictionaries & Lookup (#19)

# $error is a technical reason; $folder a path.
dicts-warn-folder-settings = Não foi possível ler as definições das pastas de dicionários, pelo que só é pesquisada a pasta do Verso. { $error }
dicts-warn-folder-absent = { $folder } não está disponível.
dicts-warn-folder-limit = { $folder } tem demasiados ficheiros; alguns dicionários podem estar em falta.
dicts-warn-sets-not-added = Não foi possível adicionar novos dicionários aos conjuntos. { $error }
dicts-warn-prefs-unreadable = Não foi possível ler as preferências dos dicionários, pelo que todos estão ativos na ordem encontrada. Alterar um dicionário substitui as preferências guardadas. { $error }
dicts-err-forget-present = Só é possível esquecer um dicionário em falta. Reanalise primeiro.
dicts-err-delete-failed = Não foi possível eliminar o dicionário. { $error }
dicts-err-delete-missing = Este dicionário já não está instalado.
dicts-err-delete-not-native = Só um dicionário na pasta do Verso pode ser eliminado aqui.
dicts-err-delete-read-detail = Não foi possível ler os dicionários instalados.
dicts-err-delete-stopped = O serviço de dicionários parou. Tente novamente.
dicts-err-prefs-reread = As preferências dos dicionários voltaram a ser lidas, pelo que nada foi alterado. Faça a alteração novamente.
dicts-err-prefs-too-big = As preferências dos dicionários excedem o limite de 1 MiB. Remova conjuntos sem uso ou esqueça dicionários em falta primeiro.
dicts-assigned-to = Atribuído a { $name }
dicts-built-in = Integrado
dicts-card-always-bottom = Sempre no fundo
dicts-card-away-from-word = Abre longe da palavra
dicts-card-away-sub = Desligado: o cartão pequeno abre longe da palavra
dicts-delete = Eliminar
dicts-delete-dictionary = Eliminar…
dicts-delete-dictionary-message = Eliminar “{ $name }”? Os seus ficheiros são removidos da pasta de dicionários do Verso e é esquecido em todos os conjuntos. Isto não pode ser anulado.
dicts-delete-dictionary-title = Eliminar dicionário
dicts-delete-set-message = Eliminar “{ $name }”? A ordem dos dicionários, o estado ativo/inativo e os idiomas são removidos. Os livros que o usavam passam para o conjunto do seu idioma ou para Predefinido.
dicts-delete-set-title = Eliminar conjunto
dicts-deleting = A eliminar…
dicts-detail-from-pack = De Obter dicionários: { $name }.
dicts-detail-read-error = Erro de leitura:
dicts-detail-source = Origem:
dicts-detail-source-path = Caminho de origem:
dicts-details = Detalhes
dicts-details-title = Detalhes do dicionário
dicts-disable = Desativar
dicts-edit-language-codes = Editar códigos de idioma
dicts-editor-languages-placeholder = Códigos de idioma
dicts-editor-set-placeholder = Nome do conjunto
dicts-enable = Ativar
dicts-enter-set-name = Escreva um nome
dicts-folders = Pastas
dicts-forget = Esquecer dicionário
dicts-forget-sub = Remover as suas preferências de todos os conjuntos
dicts-get-dictionaries = Obter dicionários
dicts-hint-languages = Códigos de idioma, separados por vírgulas: en, ru, fr. Em branco limpa-os. Atribuir um idioma move-o do conjunto anterior.
dicts-hint-new = Os novos conjuntos começam com todos os dicionários desativados. Ative-os pela ordem em que quer que sejam consultados.
dicts-hint-rename = Escolha um nome para este conjunto de dicionários.
dicts-invalid-language-tag = Código de idioma inválido
dicts-languages = Idiomas
dicts-loc-needs-preparation = Precisa de preparação · { $location }
dicts-loc-read-error = Erro de leitura · { $location }
dicts-lookup-card = Cartão de consulta
dicts-missing = Em falta
dicts-missing-details = Este dicionário já não está no disco. A sua ordem e estado ativo/inativo mantêm-se em todos os conjuntos até o esquecer.
dicts-missing-title = Dicionário em falta
dicts-move-error = Não foi possível mover este dicionário. Toque em Reanalisar e tente novamente.
dicts-new-set = Novo conjunto
dicts-no-read-error = Sem erro de leitura.
dicts-not-installed = Não instalado
dicts-note-card = O cartão abre no tamanho em que o deixou: o botão expandir junto a × alterna-o. Em horizontal, o fundo significa o lado direito.
dicts-note-checking = A verificar dicionários…
dicts-note-dictionary-other = Este dicionário está noutra pasta, pelo que só pode ser desativado aqui.
dicts-note-dictionary-pack = Este dicionário veio de Obter dicionários. Remova-o lá.
dicts-remove-in-get-dictionaries = Remover em Obter dicionários
dicts-note-empty-set = Nenhum dicionário encontrado. Adicione uma pasta ou copie ficheiros StarDict para a pasta de dicionários do Verso.
dicts-note-set = As consultas seguem a ordem numerada. Toque num círculo para ativar ou desativar.
dicts-note-sets = As alterações guardam-se de imediato. Toque numa linha para gerir.
dicts-note-warnings = Algumas pastas ou preferências tiveram problemas. Toque aqui para detalhes.
dicts-note-wordforms = Usadas para encontrar formas base quando um dicionário não tem entrada para uma palavra. Toque numa linha para detalhes.
dicts-problems-title = Problemas de dicionários
dicts-rename = Mudar nome
dicts-rescan = Reanalisar
dicts-retry-reading = Tentar ler novamente
dicts-save-prefs-error = Não foi possível guardar as preferências de dicionários: { $error }
dicts-save-setting-error = Não foi possível guardar a definição
dicts-section-options = Opções
dicts-set-default = Predefinido
dicts-set-fallback-sub = Alternativa para livros sem conjunto
dicts-set-languages-sub = Idiomas: { $languages }
dicts-set-no-languages = Sem idiomas atribuídos
dicts-title = Dicionários
dicts-title-dictionary = Dicionário
dicts-title-new-set = Novo conjunto
dicts-title-rename-set = Mudar nome do conjunto
dicts-title-set = Conjunto de dicionários
dicts-title-set-languages = Definir idiomas
dicts-unassigned = Não atribuído
dicts-unavailable = Esse dicionário já não está disponível
dicts-unreadable-tap = Não foi possível ler · Toque para detalhes
dicts-wordforms = Formas de palavras
dicts-wordforms-builtin-detail = Integrado no Verso.
dicts-wordforms-details-title = Formas de palavras ({ $language })
dicts-wordforms-error-detail = Não foi possível ler, pelo que as palavras de { $language } não têm formas base. Reanalisar tenta novamente.
dicts-wordforms-files = Ficheiros na pasta hunspell: { $files }
dicts-wordforms-footer = Quando um dicionário não tem entrada para uma palavra selecionada em { $language }, o Verso procura as suas formas base.
dicts-wordforms-hunspell-detail = Origem: dicionário Hunspell { $dictionary } ({ $encoding }).
dicts-wordforms-need-attention =
    { $count ->
        [one] { $count } precisa de atenção
       *[other] { $count } precisam de atenção
    }
dicts-wordforms-none = Nenhum instalado
dicts-wordforms-not-installed-detail = Não instalado. Quando uma versão o incluir, as formas de palavras de { $language } aparecem em Definições → Atualizações e transferências → Transferências.
dicts-wordforms-not-used = Não usado ({ $why }): { $files }
dicts-wordforms-offer-sub = Não instalado · Transferência de { $size }
dicts-wordforms-pack-detail = Origem: { $source }
dicts-wordforms-row-title = Formas de palavras ({ $language })
dicts-wordforms-russian-available = Russo disponível
dicts-wordforms-unsupported-detail = O dicionário Hunspell { $dictionary } usa a codificação { $encoding }, que o Verso não consegue ler, pelo que as palavras de { $language } não têm formas base. Instale uma cópia UTF-8 e toque em Reanalisar.
dicts-wordforms-unsupported-sub = Codificação { $encoding } não suportada · use uma cópia UTF-8
dicts-wordforms-unused-first = só é usado o primeiro por nome
dicts-wordforms-unused-own = { $language } usa as suas próprias formas de palavras
lookup-action-extend = Alargar
lookup-action-highlight = Destacar
lookup-action-note = Nota
lookup-action-search = Procurar
lookup-bar-dict = Dic.
lookup-bar-extend = Alargar
lookup-bar-highlight = Destacar
lookup-bar-note = Nota
lookup-bar-search = Procurar
lookup-bar-translate = Traduzir
lookup-bar-wiki = Wiki
lookup-base-forms-of =
    { $count ->
        [one] Forma base de “{ $query }”
       *[other] Formas base de “{ $query }”
    }
lookup-char-count =
    { $count ->
        [one] { $count } caráter
       *[other] { $count } carateres
    }
lookup-choice-chosen = Escolhido
lookup-choice-this-book = Este livro
lookup-choose-language = Escolher idioma
lookup-connecting-wifi = A ligar ao Wi-Fi…
lookup-dict-current = Atual
lookup-download = Transferir
lookup-download-size = Transferir ({ $size })
lookup-empty-query = Consultar uma palavra
lookup-entry-count =
    { $count ->
        [one] { $count } entrada
       *[other] { $count } entradas
    }
lookup-forms-hint = As formas de palavras em russo encontram formas base como читать para читала.
lookup-found-count = { $count } encontrados
lookup-layout-error = Não foi possível paginar este texto: { $error }
lookup-looking-up = A consultar…
lookup-entry-no-text = Esta entrada não tem definição em texto suportado.
lookup-entries-omitted = [Restantes entradas omitidas]
lookup-manage = Gerir dicionários
lookup-match-base-form = { $headwords } (forma base)
lookup-match-current = Atual
lookup-match-parts = { $headwords } (partes)
lookup-msg-disabled = Todos os dicionários estão desativados. Abra Dicionários para ativar um.
lookup-msg-incomplete = Pesquisa incompleta: não foi possível ler alguns dicionários. Abra Gerir dicionários para detalhes.
lookup-msg-missing = Nenhum dicionário encontrado. Adicione um dicionário StarDict à pasta dictionaries/ do Verso, depois abra Dicionários e toque em Reanalisar.
lookup-msg-no-result = Sem definição. Edite a palavra acima ou mude de dicionário.
lookup-msg-no-result-long = Sem definição. Tente outro conjunto de dicionários.
lookup-msg-read-error = Não foi possível ler esta entrada. Abra Gerir dicionários para detalhes ou escolha outro resultado.
lookup-parts-of = Partes de “{ $query }”
lookup-picker-back = Voltar
lookup-picker-choose-set = Escolha um conjunto para este livro
lookup-picker-no-languages = Sem idiomas atribuídos
lookup-picker-set-change = Conjunto: { $set } · Alterar
lookup-preparing = A preparar…
lookup-provider-deepl-api-key = Com a sua chave API
lookup-provider-deepl-no-from = Não traduz de { $language }, pelo que responde o Google
lookup-provider-deepl-no-into = Não traduz para { $language }, pelo que responde o Google
lookup-provider-google = Google Tradutor
lookup-provider-google-sub = Sem configuração necessária
lookup-retry = Tentar novamente
lookup-save-prefs-error = Não foi possível guardar as preferências de dicionários
lookup-searching = A procurar…
lookup-submit = Consultar
lookup-tab-dictionary = Dicionário
lookup-tab-translate = Traduzir
lookup-tab-wikipedia = Wikipédia
lookup-title-dictionary = Consultar palavra
lookup-title-translate = Traduzir texto
lookup-title-wikipedia = Procurar na Wikipédia
lookup-translate-already-in = Isto já está em { $language }
lookup-translate-already-in-body = Já está no idioma para o qual traduz. Escolha outro idioma.
lookup-translate-auto = Auto
lookup-translate-auto-detected = Auto ({ $language })
lookup-translate-detect-auto = Detetar automaticamente
lookup-translate-fallback-from = { $service } · O DeepL não traduz de { $language }
lookup-translate-fallback-into = { $service } · O DeepL não traduz para { $language }
lookup-translate-fallback-no-key = { $service } · Sem chave DeepL guardada
lookup-translate-into-which = Traduzir para que idioma?
lookup-translate-unasked = Edite as palavras acima para traduzir.
lookup-translate-waiting = A traduzir…
lookup-wiki-empty-article = Este artigo não tem texto para mostrar.
lookup-wiki-no-article-edit = Edite as palavras acima ou escolha outro idioma.
lookup-wiki-no-exact = Sem correspondência exata · { $count }
lookup-wiki-opening = A abrir “{ $title }”…
lookup-wiki-other-matches = Outros resultados
lookup-wiki-redirected = Redirecionado de “{ $from }”
lookup-wiki-result-count =
    { $count ->
        [one] { $count } resultado
       *[other] { $count } resultados
    }
lookup-wiki-searching = A procurar na Wikipédia ({ $language })…
lookup-wiki-unasked = Edite as palavras acima para consultar.
lookup-word-placeholder = Palavra
online-err-busy = Demasiados pedidos desta rede. Aguarde um minuto e tente novamente.
online-err-choose-another-language = Escolha outro idioma.
online-err-connecting = Tente novamente dentro de instantes.
online-err-no-article = Pode ter sido movido ou eliminado.
online-err-no-connection = Verifique se uma rede guardada está ao alcance e tente novamente.
online-err-query-too-long = Consulte poucas palavras de cada vez.
online-err-quota = Atingiu o limite mensal de carateres. Mude para Google nas Definições ou tente mais tarde.
online-err-refused = Respondeu “{ $code }”. Tente novamente mais tarde.
online-err-status = Respondeu com o erro { $code }. Tente novamente mais tarde.
online-err-text-too-long = Selecione até 4 000 carateres de cada vez.
online-err-timeout = A ligação pode estar lenta.
online-err-title-busy = { $service } está ocupado
online-err-title-connecting = O Wi-Fi ainda está a ligar
online-err-title-language = { $service } não tem este idioma
online-err-title-no-article = Artigo não encontrado
online-err-title-no-connection = Não foi possível ligar ao Wi-Fi
online-err-title-problem = { $service } teve um problema
online-err-title-query-too-long = Texto demasiado longo para consultar
online-err-title-quota = Quota de { $service } excedida
online-err-title-same-language = Os dois idiomas são iguais
online-err-title-text-too-long = Texto demasiado longo para traduzir
online-err-title-timeout = { $service } demorou demasiado a responder
online-err-title-tls = Não foi possível estabelecer uma ligação segura
online-err-title-unauthorized = { $service } rejeitou a chave API
online-err-title-unreachable = Não foi possível contactar { $service }
online-err-title-wifi-off = Wi-Fi desligado
online-err-tls = Verifique se a data e hora do { $device } estão certas e tente novamente.
online-err-too-large = A resposta é demasiado grande para mostrar.
online-err-unauthorized = Verifique a chave API DeepL em Definições → Dicionários e tradução → Traduzir, ou cole-a em Transferir Wi-Fi.
online-err-unreachable = Esta rede pode não ter acesso à internet.
online-err-unreadable = Não foi possível ler a resposta.
online-err-wifi-off = Ative-o na gaveta superior ou nas definições do { $device } e tente novamente.

## Setup, Wi-Fi Transfer, Downloads & Get Dictionaries (#20)

setup-page-welcome = Bem-vindo
setup-page-library = Biblioteca
setup-page-turning = Virar páginas
setup-page-layout = A sua página
setup-page-koreader = Do KOReader
setup-page-ready = Pronto
setup-skip = Ignorar
setup-back = Voltar
setup-next = Seguinte
setup-finish = Começar a ler
setup-skip-setup = Ignorar configuração
setup-start = Iniciar
setup-add-folder = Adicionar outra pasta…
setup-welcome-subtitle = Algumas escolhas antes de começar. Pode alterar tudo depois nas Definições.
setup-library-intro = O Verso mostra livros EPUB, PDF, FB2, BD, Markdown e texto das pastas ativas e subpastas.
setup-turning-hint-portrait = Toque na página acima para testar. Deslizar para a esquerda ou direita também vira páginas.
setup-turning-hint-landscape = Toque na página à esquerda para testar. Deslizar para a esquerda ou direita também vira páginas.
setup-zone-back = Voltar: página anterior.
setup-zone-next = Seguinte: página seguinte.
setup-zone-menu = Menu: índice, notas, tamanho da letra e mais.
setup-zone-bookmark = Marcador: marca ou desmarca a página.
setup-corner-note = Toque novamente para remover o marcador.
setup-gesture-menu = Toque no centro de uma página para o menu.
setup-gesture-drawer = Deslize do topo para luz, Wi-Fi e Definições.
setup-gesture-lookup = Prima sem soltar numa palavra para consultar o dicionário.
setup-gesture-bookmark = Toque no canto superior direito para marcar uma página.
setup-updates-every = A cada { $hours } horas, apenas quando o Wi-Fi já estiver ligado.
setup-ready-rerun = Executar configuração novamente: Definições → Ajuda.
setup-koreader-intro = Importe progresso, destaques, notas e marcadores do KOReader.
setup-waiting-library = A aguardar a análise da biblioteca…
setup-page-count = { $current } de { $total }
transfer-stop-title = Parar transferência Wi-Fi?
transfer-stop-message = Ainda está a receber um ficheiro. Parar agora vai cancelá-lo.
transfer-keep-waiting = Continuar à espera
transfer-stop-button = Parar
transfer-restart-title = Reinicie o Verso para aplicar alterações
transfer-restart-button = Reiniciar
transfer-exit-button = Sair
transfer-restart-message = Alterou os dados do Verso por Wi-Fi. O Verso lê-os ao iniciar e, até lá, pode gravar por cima das alterações. Reinicie agora para as aplicar.
transfer-exit-message = Alterou os dados do Verso por Wi-Fi. Saia do Verso e abra-o novamente para aplicar as alterações; até lá, pode gravar por cima delas. Sair não guarda.
transfer-later-toast = O Verso pode sobrescrever alterações até reiniciar.
transfer-restarting = A reiniciar…
transfer-stopping = A parar…
transfer-start-again = Iniciar novamente
transfer-saved-networks = O Verso usa as redes guardadas nas definições do { $device }.
transfer-starting-title = A ligar o Wi-Fi…
transfer-waiting-title = A aguardar ligação Wi-Fi…
transfer-no-network-title = O Wi-Fi não ligou
transfer-no-network-note = Verifique a rede nas definições do { $device } e tente novamente.
transfer-stopped-title = Transferência Wi-Fi parada
transfer-stopped-idle-note = Para após 10 minutos sem atividade para poupar bateria.
transfer-stopped-slept-note = Interrompe-se enquanto o { $device } está em suspensão.
transfer-failed-wifi-title = Não foi possível ligar o Wi-Fi
transfer-failed-wifi-note = Tente novamente ou ligue o Wi-Fi nas definições do { $device }.
transfer-failed-port-title = A porta 80 está em uso
transfer-failed-port-note = Outro programa no { $device } está a usá-la.
transfer-failed-server-title = Não foi possível iniciar a transferência Wi-Fi
transfer-failed-server-note = Tente novamente. Os detalhes estão em verso.log.
transfer-open-prompt = No telemóvel ou computador, abra
transfer-or-ip = ou { $ip }
transfer-code-label = Código
transfer-code-note = Apenas na mesma rede Wi-Fi. O código QR inclui o código.
transfer-no-code-label = Sem código
transfer-no-code-note = Qualquer pessoa nesta rede Wi-Fi pode abri-lo. Volte a ativar o código em Definições → Wi-Fi e transferência.
transfer-received-label = Recebidos
transfer-received-empty = Os livros e dicionários enviados aparecem aqui.
transfer-activity-receiving = a receber…
transfer-activity-deleted = Eliminado: { $name }
transfer-activity-dictionary = Dicionário: { $name }
transfer-setting-sync-saved = Início de sessão de sincronização guardado
transfer-setting-translate = Traduzir: { $provider }
downloads-install = Instalar
downloads-remove = Remover
downloads-row-installed = Instalado · { $size }
downloads-row-available = Transferência de { $size }
downloads-row-update-first = Transferência de { $size } · Atualize o Verso primeiro
downloads-checking = A procurar transferências…
downloads-note = Instalar ou remover tipos de letra ou formas de palavras reinicia o Verso. Os seus livros, definições e posições de leitura mantêm-se.
downloads-empty-title = Ainda sem transferências
downloads-empty-note = Tipos de letra e formas de palavras opcionais aparecem aqui.
downloads-update-first = Atualize o Verso primeiro
downloads-update-first-note = As transferências vêm da versão mais recente, Verso { $version }. Atualize em Definições → Atualizações e transferências.
module-remove-title = Remover { $name }?
module-remove-message = O Verso reinicia para o Início para o remover. Os seus { $size } de ficheiros são eliminados na próxima atualização ou transferência.
module-install-message = { $about }Transferência de { $download }, { $unpacked } após instalação. O Verso reinicia para o Início para o instalar.
module-fonts-reopen-note = O Verso precisa de paginar os livros novamente. Podem demorar mais a abrir da primeira vez.
module-blocked-remove = Inicie o Verso normalmente para remover transferências.
module-blocked-install = Inicie o Verso normalmente para instalar transferências.
get-dicts-heading-books = Nos idiomas dos seus livros
get-dicts-heading-others = Outros idiomas
get-dicts-state-installed = Instalado
get-dicts-state-update = Atualizar
get-dicts-state-waiting = Em espera
get-dicts-state-preparing = A preparar…
get-dicts-state-downloading = A transferir { $percent }%
get-dicts-state-unpacking = A extrair…
get-dicts-state-installing = A instalar…
get-dicts-state-removing = A remover…
get-dicts-thesaurus = Dicionário de sinónimos ({ $language })
get-dicts-licence = Licença: { $licence }.
get-dicts-source = Origem: { $url }
get-dicts-search-placeholder = Idioma ou dicionário
get-dicts-needs-newer = Atualizar Verso
get-dicts-failed = Falhou
get-dicts-note-fetching = A obter a lista de dicionários…
get-dicts-note-stale = A mostrar a lista de { $date }. { $error }
get-dicts-note-checking = A procurar novos dicionários…
get-dicts-note-ready = Os dicionários instalam-se em segundo plano. Toque num para detalhes.
get-dicts-toast-removed = { $name } removido
get-dicts-toast-ready = { $name } pronto
get-dicts-empty-search = Nenhum dicionário encontrado
get-dicts-empty = Sem dicionários para mostrar
pack-sheet-installed = Instalado: { $unpacked }.
pack-sheet-removing = A remover os seus { $unpacked }.
pack-sheet-large = Transferência grande: { $download }, e { $unpacked } após instalação. Ligue primeiro o carregador.
pack-sheet-update = Atualização: transferência de { $download }, { $unpacked } após instalação.
pack-sheet-available = Transferência de { $download }, { $unpacked } após instalação.
pack-sheet-needs-newer = Precisa do Verso { $version } ou mais recente. Atualize o Verso em Definições → Atualizações e transferências.
get-dicts-action-update = Atualizar
get-dicts-action-stop = Parar

## Weekdays & Reading Stats (#25)

weekday-short-1 = Seg
weekday-short-2 = Ter
weekday-short-3 = Qua
weekday-short-4 = Qui
weekday-short-5 = Sex
weekday-short-6 = Sáb
weekday-short-7 = Dom
weekday-initial-1 = S
weekday-initial-2 = T
weekday-initial-3 = Q
weekday-initial-4 = Q
weekday-initial-5 = S
weekday-initial-6 = S
weekday-initial-7 = D
stats-books-count =
    { $count ->
        [one] { $count } livro
       *[other] { $count } livros
    }
stats-books-empty-all = Ainda nenhum livro lido.
stats-books-empty-finished = Ainda nenhum livro terminado.
stats-books-finished-count =
    { $count ->
        [one] { $count } terminado
       *[other] { $count } terminados
    }
stats-calendar-landscape-note = { $duration } · { $days }d
stats-calendar-tap-hint = Toque num dia para ver sessões
stats-cell-hours-min = { $hours }h{ $minutes }
stats-chart-daily = Leitura diária
stats-chart-days-read = { $days } de leitura
stats-chart-days-read-goal = { $days } de leitura · meta { $goal }
stats-chart-monthly = Leitura mensal
stats-chart-weekly = Leitura semanal
stats-chart-yearly = Leitura anual
stats-chart-pages-goal = { $days } de leitura · meta { $goal } págs.
stats-compact-min = { $minutes }m
stats-compact-pages = { $pages }p
stats-daily-goal-heading = Meta diária de leitura
stats-daily-goal-label = Meta diária
stats-day-empty = Sem leitura registada neste dia.
stats-day-summary = { $duration } · { $pages } · { $sessions }
stats-day-title = { $weekday }, { $date }
stats-days =
    { $count ->
        [one] { $count } dia
       *[other] { $count } dias
    }
stats-days-compact = { $days }d
stats-empty-note = Abra um livro e leia algumas páginas. O tempo de leitura, séries e histórico aparecem aqui.
stats-empty-title = Ainda sem estatísticas de leitura
stats-filter-all = Tudo
stats-filter-finished = Terminado
stats-finished-date = Terminado: { $date }
stats-finished-on = Terminado em { $date }
stats-first-read = Primeira leitura: { $date }
stats-goal-kind-pages = Páginas
stats-goal-kind-time = Tempo
stats-goal-left = Faltam { $duration }
stats-goal-met = Meta atingida
stats-goal-pages-label =
    { $count ->
        [one] { $formatted } página
       *[other] { $formatted } páginas
    }
stats-goal-pages-left =
    { $count ->
        [one] Falta { $formatted } página
       *[other] Faltam { $formatted } páginas
    }
stats-goal-pages-pill =
    { $count ->
        [one] Meta: { $goal } pág.
       *[other] Meta: { $goal } págs.
    }
stats-goal-pages-today-progress =
    { $count ->
        [one] Hoje: { $done } / { $goal } página
       *[other] Hoje: { $done } / { $goal } páginas
    }
stats-goal-pill = Meta { $goal }
stats-goal-today-progress = Hoje: { $done } / { $goal }
stats-group-by-book = Agrupar por livro
stats-kpi-avg-day = Média / dia
stats-kpi-books-finished = Terminados
stats-kpi-days-read = Dias lidos
stats-kpi-pages-read = Páginas lidas
stats-kpi-reading-pace = Ritmo
stats-kpi-time-read = Tempo lido
stats-legend-less = Menos
stats-legend-more = Mais
stats-longest-label = Mais longa
stats-month-finished =
    { $count ->
        [one] { $count } terminado
       *[other] { $count } terminados
    }
stats-no-sessions = Sem sessões
stats-no-time-logged = Sem tempo registado
stats-pace-wpm = { $wpm } ppm
stats-pages =
    { $count ->
        [one] { $formatted } pág.
       *[other] { $formatted } págs.
    }
stats-period-month = { $month } { $year }
stats-period-range = { $y1 } – { $y2 }
stats-period-week = { $d1 } { $m1 } – { $d2 } { $m2 } { $year }
stats-reading-sessions = Sessões de leitura ({ $count })
stats-removed-from-library = Removido da biblioteca
stats-removed-tag = Removido
stats-save-goal-error = Não foi possível guardar a meta
stats-save-setting-error = Não foi possível guardar a definição
stats-sessions-count =
    { $count ->
        [one] { $count } sessão
       *[other] { $count } sessões
    }
stats-set-goal = Nova meta
stats-short-hours = { $hours }h
stats-short-hours-min = { $hours }h { $minutes }m
stats-short-kpages = { $thousands }k
stats-span-all-time = Todo
stats-span-month = Mês
stats-span-week = Semana
stats-span-year = Ano
stats-status-finished = Terminado
stats-status-rereading = A reler
stats-streak-label = Série
stats-tab-books = Livros
stats-tab-calendar = Calendário
stats-tab-overview = Resumo
stats-thousands-sep = {" "}
stats-title = Estatísticas
stats-under-min-short = <1m
stats-untimed-finished = Marcado como terminado. Sem tempo registado no Verso (importado ou anterior).
stats-untimed-finished-on = Terminado em { $date }. Sem tempo registado no Verso (importado ou anterior).
stats-untitled = Sem título
stats-zero-mins = 0 min

## Wi-Fi Transfer Web App (#27)

web-book-added = Adicionado “{ $title }”.
web-book-added-as = Adicionado “{ $title }” (guardado como { $filename }).
web-book-dnf = não terminado
web-book-dnf-progress = não terminado · { $percent }%
web-book-done = terminado
web-book-done-rereading = terminado · a reler { $percent }%
web-book-download-title = Transferir { $name }
web-book-finished-title = Terminado em { $date }
web-book-invalid-header = { $name }: este ficheiro não é um { $format } válido. Use o separador Ficheiros para outros ficheiros.
web-book-new = novo
web-book-unsupported = { $name }: só podem ser adicionados aqui livros EPUB, PDF, FB2, BD (CBZ, CBT), Markdown e texto (TXT). Use o separador Ficheiros para outros ficheiros.
web-book-word = livro
web-books-drop = Largue livros aqui, ou
web-books-empty = Ainda não há livros na biblioteca.
web-books-formats = Aceita ficheiros .epub, .pdf, .fb2, .fbz, .fb2.zip, .cbz, .cbt, .md, .markdown e .txt.
web-books-group-loose = Livros soltos
web-books-group-root-loose = { $root } (soltos)
web-books-readonly = Os livros são só de leitura até o Verso reiniciar, porque alterou os seus dados em Ficheiros. Toque em Concluído no { $device } e depois em Reiniciar.
web-books-search-empty = Nenhum livro corresponde a “{ $query }”.
web-cancel = Cancelar
web-choose-dest-first = Escolha primeiro uma pasta de destino.
web-choose-files = Escolher ficheiros
web-close = Fechar
web-confirm-delete-all-title = Eliminar tudo de “{ $name }”?
web-confirm-delete-book = Isto remove o ficheiro do livro e o seu progresso de leitura do { $device }.
web-confirm-delete-dict = Isto remove o dicionário e a respetiva cache de índice da pasta do Verso.
web-confirm-delete-file = Isto remove o ficheiro do { $device }.
web-confirm-delete-folder-fallback = Isto remove a pasta e tudo o que contém.
web-confirm-delete-koreader = O KOReader e todas as suas definições, progresso de leitura e destaques serão perdidos. Esta ação não pode ser anulada.
web-confirm-delete-library = Esta é, ou contém, uma pasta da biblioteca: todos os livros nela existentes são eliminados, com o respetivo progresso de leitura. Esta ação não pode ser anulada.
web-confirm-delete-link = Isto remove a ligação do { $device } (o destino não é eliminado).
web-confirm-delete-shot = Isto remove a captura de ecrã do { $device }.
web-confirm-delete-title = Eliminar “{ $name }”?
web-create = Criar
web-deepl-key-hint = As chaves gratuitas (até 500 000 carateres/mês em deepl.com) terminam em :fx; as chaves Pro são detetadas automaticamente. Idiomas não suportados pelo DeepL recorrem ao Google Tradutor. A sua chave é guardada apenas neste { $device } e omitida dos relatórios de diagnóstico. Esta página não está encriptada, pelo que outros na rede poderiam ler a chave: cole-a apenas numa rede em que confie.
web-deepl-key-label = Chave API DeepL
web-deepl-key-placeholder = Cole a chave API DeepL (chaves gratuitas terminam em :fx)
web-deepl-key-removed = Chave API DeepL removida.
web-deepl-key-saved = Chave API DeepL guardada e mudado para DeepL.
web-deepl-paste-first = Cole primeiro uma chave API DeepL.
web-deepl-remove = Remover chave
web-deepl-save = Guardar chave
web-deepl-saved-badge = ✓ Guardada
web-delete = Eliminar
web-delete-book-failed = Não foi possível eliminar o livro.
web-delete-dict-failed = Não foi possível eliminar o dicionário.
web-delete-everything = Eliminar tudo
web-delete-failed = Não foi possível eliminar.
web-delete-label = Eliminar { $name }
web-delete-shot-failed = Não foi possível eliminar a captura de ecrã.
web-deleted-item = “{ $name }” eliminado.
web-dict-fallback-name = dicionário
web-dict-incomplete = Os ficheiros do dicionário estão incompletos.
web-dict-installed = { $name } instalado.
web-dict-start-failed = Não foi possível iniciar o envio do dicionário.
web-dict-unpacking = a extrair…
web-dict-unsupported-archive = { $name }: formato de ficheiro comprimido não suportado. Extraia-o primeiro ou volte a comprimi-lo como .zip, .tar.gz ou .tar.bz2.
web-dict-unsupported-file = { $name }: envie um ficheiro .zip, .tar.gz ou .tar.bz2, ou ficheiros StarDict soltos. Use o separador Ficheiros para outros ficheiros.
web-dict-upload-cancelled = Envio do dicionário cancelado.
web-dict-upload-incomplete = O envio do dicionário não terminou. Tente novamente.
web-dict-words =
    { $count ->
        [one] { $formatted } palavra
       *[other] { $formatted } palavras
    }
web-dicts-drop = Largue aqui um ficheiro StarDict comprimido ou ficheiros soltos, ou
web-dicts-empty = Ainda não há dicionários instalados.
web-dicts-formats = Aceita .zip, .tar.gz, .tar.bz2 ou ficheiros soltos .ifo/.idx/.dict/.syn.
web-dicts-installed =
    { $count ->
        [one] { $count } dicionário instalado
       *[other] { $count } dicionários instalados
    }
web-dismiss = Dispensar
web-download = Transferir
web-download-all-zip = Transferir tudo (.zip)
web-download-label = Transferir { $name }
web-enter-name = Introduza um nome.
web-files-drop = Largue ficheiros aqui, ou
web-files-files-count =
    { $count ->
        [one] { $count } ficheiro
       *[other] { $count } ficheiros
    }
web-files-folders-count =
    { $count ->
        [one] { $count } pasta
       *[other] { $count } pastas
    }
web-files-live-note = O Verso aplica estas alterações ao reiniciar: toque em Concluído no { $device } e depois em Reiniciar. Até lá, o separador Livros é só de leitura.
web-restart-first = Reinicie primeiro o Verso para aplicar as alterações: toque em Concluído no { $device }.
web-files-show-hidden = Mostrar ficheiros ocultos
web-files-shortcut-books = Livros
web-files-shortcut-fonts = Tipos de letra
web-files-shortcut-dictionaries = Dicionários
web-files-shortcut-exports = Exportações
web-files-shortcut-screenshots = Capturas de ecrã
web-files-shortcut-sleep = Imagens de suspensão
web-files-shortcut-reports = Relatórios
web-files-shortcut-everything = Tudo
web-folder-create-failed = Não foi possível criar a pasta.
web-folder-created = Pasta “{ $name }” criada.
web-folder-empty = Esta pasta está vazia.
web-folder-holds = Esta pasta contém { $files } e { $folders } ({ $size }). Todo o conteúdo será eliminado.
web-folder-holds-more = Esta pasta contém mais de { $files } e { $folders } ({ $size }). Todo o conteúdo será eliminado.
web-folder-name-placeholder = Nome da pasta
web-folder-open-failed = Não foi possível abrir essa pasta.
web-folder-readonly = Esta pasta é só de leitura.
web-footer-source = Código-fonte (AGPLv3)
web-gone-body = Abra novamente a transferência Wi-Fi no { $device } e recarregue esta página.
web-gone-title = A transferência Wi-Fi terminou
web-hl-books-count =
    { $count ->
        [one] { $count } livro com realces
       *[other] { $count } livros com realces
    }
web-hl-bookmarks-count =
    { $count ->
        [one] { $count } marcador
       *[other] { $count } marcadores
    }
web-hl-color-blue = Azul
web-hl-color-green = Verde
web-hl-color-orange = Laranja
web-hl-color-pink = Rosa
web-hl-color-yellow = Amarelo
web-hl-count =
    { $count ->
        [one] { $count } realce
       *[other] { $count } realces
    }
web-hl-download-label = Transferir realces de { $name }
web-hl-download-title = Transferir realces em Markdown
web-hl-empty = Ainda sem realces.
web-hl-notes-count =
    { $count ->
        [one] { $count } nota
       *[other] { $count } notas
    }
web-hl-preview-bookmark = Marcador
web-hl-preview-error = Não foi possível carregar os realces deste livro.
web-hl-preview-label = Pré-visualizar realces de { $name }
web-hl-preview-loading = A carregar realces…
web-hl-preview-note = Nota
web-hl-preview-title = Pré-visualizar realces
web-hl-preview-untitled = Sem título
web-hl-preview-untitled-chapter = Capítulo sem título
web-hl-search-empty = Nenhum livro com realces corresponde a “{ $query }”.
web-hl-style-highlight = Destacar
web-hl-style-strikethrough = Riscar
web-hl-style-underline = Sublinhar
web-kept-existing = Foi mantido o ficheiro já existente: { $name }.
web-login-busy = Aguarde um momento e tente novamente.
web-login-new-code = Demasiadas tentativas. O { $device } mostra agora um novo código.
web-login-wrong = Esse código não funcionou. Verifique o código no { $device }.
web-more-queued =
    { $count ->
        [one] Mais { $count } em fila
       *[other] Mais { $count } em fila
    }
web-move = Mover
web-move-confirm-title = Mover “{ $name }”?
web-move-dialog-title = Mover “{ $name }”
web-move-failed = Não foi possível mover.
web-move-here = Mover para aqui
web-move-label = Mover { $name }
web-needs-documents-move = O { $device } guarda os livros em “documents”: se a mover, o Início do { $device } deixará de os encontrar.
web-needs-documents-rename = O { $device } guarda os livros em “documents”: se a renomear, o Início do { $device } deixará de os encontrar.
web-needs-koreader-move = O KOReader precisa desta pasta: se a mover, o KOReader não iniciará.
web-needs-koreader-rename = O KOReader precisa desta pasta: se a renomear, o KOReader não iniciará.
web-needs-library-move = Esta é, ou contém, uma pasta de biblioteca do Verso: se a mover, o Verso não mostrará os livros até adicionar a nova localização em Definições → Biblioteca.
web-needs-library-rename = Esta é, ou contém, uma pasta de biblioteca do Verso: se a renomear, o Verso não mostrará os livros até adicionar a nova localização em Definições → Biblioteca.
web-new-folder-btn = + Nova pasta
web-new-folder-label = Nome da nova pasta
web-new-name-label = Novo nome
web-no-folders-here = Sem pastas aqui.
web-ok = OK
web-provider-google = Google Tradutor
web-readonly = Só de leitura
web-rename = Mudar nome
web-rename-confirm-title = Renomear “{ $name }”?
web-rename-dialog-title = Renomear “{ $name }”
web-rename-failed = Não foi possível renomear.
web-rename-label = Renomear { $name }
web-replace = Substituir
web-replace-body = Já existe um ficheiro com este nome nesta pasta.
web-replace-title = Substituir “{ $name }”?
web-save = Guardar
web-save-to = Guardar em:
web-search-books-label = Pesquisar livros
web-search-books-placeholder = Pesquisar livros…
web-search-highlighted-label = Pesquisar livros com realces
web-settings-sync = Sincronizar
web-settings-translation = Tradução
web-shot-close = Fechar pré-visualização
web-shot-next = Captura seguinte
web-shot-prev = Captura anterior
web-shot-view = Ver { $name }
web-shot-viewer-label = Pré-visualização de capturas — use as setas esquerda e direita para navegar, Escape para fechar
web-shots-count =
    { $count ->
        [one] { $count } captura de ecrã
       *[other] { $count } capturas de ecrã
    }
web-shots-empty = Ainda sem capturas de ecrã. No { $device }, toque no mosaico Captura de ecrã na gaveta superior para capturar após 3 segundos.
web-signin-code-label = Código
web-signin-connect = Ligar
web-signin-prompt = Introduza o código mostrado no { $device }.
web-signin-warning = Esta página não está encriptada: use a transferência Wi-Fi apenas numa rede de confiança.
web-size-b = { $value } B
web-size-gb = { $value } GB
web-size-kb = { $value } KB
web-size-mb = { $value } MB
web-status-battery = { $percent }% de bateria
web-status-battery-charging = { $percent }% de bateria, a carregar
web-status-free = { $size } livres
web-sync-address = Endereço do servidor
web-sync-enter-password = Introduza primeiro a palavra-passe.
web-sync-http-hint = Este servidor não está encriptado: as credenciais e posições de leitura podem ser lidas na rede.
web-sync-koreader-hint = O servidor público do KOReader está selecionado no { $device }, pelo que o endereço não é usado.
web-sync-crosspoint-hint = O servidor do CrossPoint Sync está selecionado no { $device }, pelo que o endereço não é usado.
web-sync-login = Início de sessão de sincronização
web-sync-mode-off = A sincronização de progresso está desativada. Ative-a e escolha o servidor no { $device }: Definições → Leitura → Sincronização de progresso.
web-sync-mode-on = Ative ou desative a sincronização e escolha o servidor no { $device }: Definições → Leitura → Sincronização de progresso.
web-sync-password = Palavra-passe
web-sync-password-hint = Apenas um hash da palavra-passe é guardado neste { $device } e nunca volta a ser mostrado: deixe o campo vazio para manter a atual. Esta página não está encriptada e outros na rede podem ler as credenciais: introduza-as apenas numa rede de confiança.
web-sync-password-placeholder = Guardada (deixe vazio para manter)
web-sync-readonly = As definições de sincronização são só de leitura até o Verso reiniciar, porque alterou dados em Ficheiros. Toque em Concluído no { $device } e depois em Reiniciar.
web-sync-save-failed = Não foi possível guardar as definições de sincronização.
sync-web-address-too-long = O endereço é demasiado longo.
sync-web-address-spaces = O endereço não pode conter espaços.
sync-web-address-scheme = O endereço deve começar por https:// ou http://.
sync-web-invalid-username = Nome de utilizador inválido.
sync-web-password-empty = Introduza uma palavra-passe.
sync-web-password-too-long = A palavra-passe é demasiado longa.
web-sync-saved = Credenciais de sincronização guardadas. Toque em Testar ligação no { $device } para verificar.
web-sync-username = Utilizador
web-tab-books = Livros
web-tab-dictionaries = Dicionários
web-tab-files = Ficheiros
web-tab-highlights = Destaques
web-tab-screenshots = Capturas de ecrã
web-tab-settings = Definições
web-translate-hint-deepl = O DeepL ({ $tier }) está ativo para idiomas suportados; outros idiomas usam o Google Tradutor.
web-translate-hint-deepl-no-key = O DeepL está selecionado, mas ainda não há chave de API guardada — a usar o Google Tradutor até colar uma abaixo.
web-translate-hint-google = O Google Tradutor está ativo. Funciona de imediato sem chave de API.
web-translate-readonly = As definições de tradução são só de leitura até o Verso reiniciar, porque alterou dados em Ficheiros. Toque em Concluído no { $device } e depois em Reiniciar.
web-translate-save-failed = Não foi possível guardar as definições de tradução.
web-translate-switched-deepl = Alterado para DeepL.
web-translate-switched-google = Alterado para Google Tradutor.
web-translation-provider = Fornecedor de tradução
web-upload-cancelled = { $name } cancelado.
web-upload-failed-status = Falha no envio ({ $status }).
web-upload-incomplete = { $name }: o envio não terminou. Tente novamente.
web-uploaded-file = { $name } enviado.
web-uploading = A enviar

## Text Sheet, Reader Menu, Layout, Reader, Search & Notes (#29)

text-sheet-tab-text = Texto
text-sheet-tab-format = Formato
text-sheet-font = Tipo de letra
text-sheet-font-cap = TIPO DE LETRA
text-sheet-size-cap = TAMANHO
text-sheet-weight-cap = ESPESSURA
text-sheet-line-spacing-cap = ENTRELINHA
text-sheet-contrast-cap = CONTRASTE
text-sheet-word-spacing-cap = ESPAÇO PALAVRAS
text-sheet-word-spacing = Espaço entre palavras
text-sheet-alignment-cap = ALINHAMENTO
text-sheet-paragraphs-cap = PARÁGRAFOS
text-sheet-paragraph-spacing = Espaçamento
text-sheet-paragraph-spacing-cap = ESPAÇO PARÁGRAFOS
text-sheet-hyphenation = Hifenização
text-sheet-book-styles = Estilos do livro
text-sheet-book-margins = Margens do livro
text-sheet-align-book = Livro
text-sheet-align-left = Esquerda
text-sheet-align-justify = Justificado
text-sheet-para-book = Livro
text-sheet-para-indent = Avanço
text-sheet-para-spaced = Espaçado
text-sheet-para-both = Ambos
text-sheet-pt = { $value } pt
font-publisher = Letra da editora
font-inter-default = Inter (predefinido)
font-loading = A carregar tipos de letra…
font-more = Mais tipos de letra…
font-more-faces = { $faces } · transferência de { $size }
font-more-size = transferência de { $size }
reader-menu-contents = Índice
reader-menu-notes = Notas
reader-menu-view = Vista
reader-menu-layout = Página
layout-title = Esquema da página
layout-bar-top = Barra superior
layout-bar-bottom = Barra inferior
layout-margin-side = Lateral
layout-margin-top = Topo
layout-margin-bottom = Fundo
layout-progress-off = Desligado
layout-progress-top = Topo
layout-progress-bottom = Fundo
layout-margin-mm = { $value } mm
layout-picker-nothing = Nada
layout-bars-cap = BARRAS
layout-progress-line-cap = LINHA DE PROGRESSO
layout-chapter-marks = Marcas de capítulo
layout-margins-cap = MARGENS
layout-margins-mm-cap = MARGENS (MM)
layout-reset = Repor
layout-tap-slot-hint = Toque num espaço para alterar o que mostra
reader-opening-book = A abrir livro
reader-laying-out = A paginar…
reader-book-fallback = Livro
reader-save-place-error = Não foi possível guardar a página
reader-save-text-error = Não foi possível guardar o texto
reader-open-picture-error = Não foi possível abrir esta imagem
reader-no-panels-found = Nenhum painel encontrado nesta página
reader-select-text-error = Não foi possível selecionar texto
reader-highlight-style-error = Não foi possível guardar o estilo de realce
reader-save-dict-set-error = Não foi possível guardar os dicionários deste livro
reader-save-wiki-lang-error = Não foi possível guardar o idioma da Wikipédia para este livro
reader-save-translate-lang-error = Não foi possível guardar o idioma de tradução
reader-save-translate-service-error = Não foi possível guardar o serviço de tradução
reader-save-card-size-error = Não foi possível guardar o tamanho do cartão
reader-back-previous = Voltar onde estava
reader-back-page = Voltar à p. { $page }
end-read-in = Lido em { $time }
end-read-in-days =
    Lido em { $time } ao longo de { $days } { $days ->
        [one] dia
       *[other] dias
    }
end-undo = Anular
end-home = Início
end-next-book = Seguinte: { $title }
end-finished = Terminado
offer-lost = Não foi possível encontrar a posição do KOReader. Aberto no início.
offer-another-device = Outro dispositivo
offer-card-title = { $device }: p. { $page } · { $percent }%
offer-ahead = À frente desta página
offer-behind = Atrás desta página
offer-ahead-at = { $age } · à frente desta página
offer-behind-at = { $age } · atrás desta página
offer-go-there = Ir para lá
offer-stay-here = Ficar aqui
sync-pill-go-there = { $device }: p. { $page } · Ir para lá
image-fit = Ajustar
bookmark-remove-title = Remover marcador e a sua nota?
bookmark-remove-several-message = Esta página tem vários marcadores e um tem nota. Removê-los apaga também a nota.
bookmark-remove-one-message = Este marcador tem uma nota. Removê-lo apaga também a nota.
bookmark-remove-action = Remover
search-title = Procurar no livro
search-placeholder = Palavra ou frase
search-submit = Procurar
search-return = Voltar
search-return-page = Voltar à página { $page }
search-result-page = { $chapter } · página { $page }
search-results = Lista
search-show-bar = Mostrar barra
search-counter = { $current } de { $total }
search-prompt = Escreva uma palavra ou frase
search-error = Não foi possível pesquisar neste livro: { $error }
search-searching = A pesquisar… { $percent }%
search-searching-matches =
    { $count ->
        [one] { $count } ocorrência
       *[other] { $count } ocorrências
    } até agora · { $percent }%
search-no-matches = Sem ocorrências para “{ $query }”
search-matches =
    { $count ->
        [one] { $count } ocorrência
       *[other] { $count } ocorrências
    }
search-first-matches =
    { $count ->
        [one] Primeira { $count } ocorrência
       *[other] Primeiras { $count } ocorrências
    }
notes-title = Notas
notes-note-title = Nota
notes-bookmark-label = Marcador
notes-not-ready = Os destaques ainda não estão prontos. Tente novamente dentro de instantes.
notes-highlight-missing = Este destaque já não existe aqui.
notes-filter-all = Tudo
notes-filter-highlights = Destaques
notes-filter-bookmarks = Marcadores
notes-import-button = Importar do KOReader
notes-export = Exportar
notes-exporting = A exportar…
notes-exported-to = Exportado para { $path }
notes-export-error = Não foi possível exportar: { $error }
notes-jump-passage = Ir para passagem
notes-jump-page = Ir para página
notes-remove = Remover
notes-add-note = Adicionar nota
notes-edit-note = Editar nota
notes-delete-note = Eliminar nota
notes-adjust = Ajustar
notes-retry-saving = Tentar guardar
notes-koreader-path-placeholder = Caminho dos metadados KOReader
notes-write-placeholder = Escrever uma nota
notes-locating = A localizar…
notes-unresolved = Não resolvidos
notes-row-note = Nota: { $note }
notes-blank-page = Uma página sem texto
notes-page-short = p. { $page }
notes-page-with-book = p. { $screen } (livro { $book })
notes-no-color-highlights = Sem realces em { $color }
notes-empty-highlights = Ainda sem destaques
notes-empty-bookmarks = Ainda sem marcadores
notes-empty-all = Ainda sem destaques nem marcadores
notes-loading = A carregar notas…
notes-load-error = Não foi possível carregar os realces: { $error }
notes-saved = Guardado
notes-saved-after-retry = Guardado após nova tentativa
notes-save-error = Não foi possível guardar os realces e notas: { $error }
notes-bookmark-error = Não foi possível marcar a página: { $error }
notes-limit-note = Uma nota pode ter até { $limit } caracteres.
notes-import-validating = A ler e validar…
notes-import-error =
    Não foi possível pré-visualizar a importação: { $error }

notes-import-path-changed = O caminho mudou. Pré-visualize o novo ficheiro para ver o conteúdo.
notes-import-choose-file = Escolha um ficheiro metadata.epub.lua e pré-visualize a importação.
notes-import-confirm = Confirmar importação
notes-import-preview = Pré-visualizar importação
notes-import-text-changed = A disposição do texto mudou. Pré-visualize novamente a importação.
notes-import-highlights-changed = Os realces mudaram. Pré-visualize novamente a importação.
notes-import-summary =
    Novos: { $highlights ->
        [one] { $highlights } realce
       *[other] { $highlights } realces
    }, { $bookmarks ->
        [one] { $bookmarks } marcador
       *[other] { $bookmarks } marcadores
    } · { $duplicates } já importados · { $unresolved } por localizar · { $unsupported } não suportados
notes-import-unresolved-highlights = Realces por localizar são importados sem página.
notes-import-unresolved-bookmarks = Marcadores por localizar são ignorados.
notes-import-one-way = Só de leitura. Os ficheiros do KOReader não mudam.
extend-previous = Anterior
extend-next = Seguinte
extend-done = Concluído
extend-save = Guardar
extend-cancel = Cancelar

## Home, Books, Library & Book Details (#31)

common-delete = Eliminar
book-author-unknown = Autor desconhecido
book-details-author = Autor: { $author }
book-details-file = Ficheiro: { $path }
book-details-language = Idioma: { $language }
book-details-metadata-error = Erro de metadados: { $error }
book-details-series = Série: { $series }
book-details-status = Estado: { $status }
book-details-status-pinned = Estado: { $status } (afixado no Início)
book-details-status-removed = Estado: { $status } (removido do Início)
book-details-title = Detalhes
book-stats-days-read = Dias de leitura: { $days }
book-stats-first-read = Primeira leitura: { $date }
book-stats-heading = Estatísticas de leitura
book-stats-pace = Ritmo de leitura: { $pace } palavras/min
book-stats-pages-read = Páginas lidas: { $pages }
book-stats-time-read = Tempo de leitura: { $duration }
book-status-did-not-finish = Abandonado
book-status-finished = Terminado
book-status-new = Novo
book-status-rereading = a reler { $percent }%
home-card-library = Biblioteca
home-card-stats = Estatísticas
home-card-stats-short = Estatísticas
home-choose-folders = Escolher pastas
home-continue-reading = Continuar a ler
home-crash-details = Detalhes
home-crash-help = Copie-o em Transferência Wi-Fi → Ficheiros → Relatórios (ou por USB) e anexe-o a um relatório de erro. Para detalhes completos do dispositivo, use Definições → Ajuda → Criar relatório de problema.
home-crash-notice = O Verso fechou inesperadamente. Foi guardado um relatório.
home-crash-saved-to = Foi guardado um relatório de problema em:
home-crash-title = O Verso fechou inesperadamente
home-finding-books = A procurar os seus livros
home-finding-books-ellipsis = A procurar livros…
home-folder-missing = O Verso não encontra a pasta da biblioteca. Pode ter sido movida ou eliminada.
home-no-books = Ainda sem livros. O Verso lê ficheiros EPUB, PDF, FB2, BD, Markdown e texto.
home-open-library-prompt = Abra um livro na Biblioteca para começar a ler
home-recent-heading = Livros recentes
home-send-books = Enviar livros por Wi-Fi
home-start-reading = Começar a ler
home-stats-goal-met = Meta atingida · { $amount }
home-stats-goal-met-short = Meta atingida hoje
home-stats-goal-min = { $done } / { $goal } hoje
home-stats-goal-min-short = { $done }/{ $goal }
home-stats-goal-pages-short =
    { $count ->
        [one] { $done }/{ $goal } pág.
       *[other] { $done }/{ $goal } págs.
    }
home-stats-goal-pages-today =
    { $count ->
        [one] { $done } / { $goal } pág. hoje
       *[other] { $done } / { $goal } págs. hoje
    }
home-stats-none-week = Nada esta semana
home-stats-none-yet = Ainda sem leitura
home-stats-pages-week = { $amount } esta semana
home-stats-today = { $duration } hoje
home-stats-week = { $duration } / sem.
home-title = Início
home-update-action = Atualizar
home-update-available = Verso { $version } disponível
library-action-delete = Eliminar
library-action-delete-dots = Eliminar…
library-action-details = Detalhes
library-action-folder-details = Detalhes
library-action-mark-all-finished = Marcar todos terminados
library-action-mark-all-unfinished = Marcar todos por terminar
library-action-mark-dnf = Marcar abandonado
library-action-mark-finished = Marcar terminado
library-action-mark-unfinished = Marcar por terminar
library-action-move = Mover
library-action-new-folder = Nova pasta…
library-action-open = Abrir
library-action-paste = Colar
library-action-pin = Fixar no Início
library-action-remove-home = Remover do Início
library-action-rename = Renomear…
library-action-search-folder = Procurar nesta pasta
library-action-search-group = Procurar neste grupo
library-action-select = Selecionar
library-action-select-all = Tudo
library-action-synopsis = Sinopse
library-action-unpin = Desafixar do Início
library-add-books-hint = Adicione livros e toque em Atualizar.
library-clash-apply-all = Aplicar aos restantes
library-clash-book = “{ $name }” ou os seus dados KOReader já existem aqui.
library-clash-file = “{ $name }” já existe aqui.
library-clash-folder = Já existe aqui uma pasta chamada “{ $name }”.
library-clash-keep-both = Manter ambos
library-clash-skip = Ignorar
library-clash-title = Nome já utilizado
library-count-items =
    { $count ->
        [one] 1 item
       *[other] { $count } itens
    }
library-count-other-files =
    { $count ->
        [one] 1 outro ficheiro
       *[other] { $count } outros ficheiros
    }
library-count-results =
    { $count ->
        [one] 1 resultado
       *[other] { $count } resultados
    }
library-counting-folder = A contar conteúdo da pasta…
library-counting-selection = A contar itens selecionados…
library-create-button = Criar
library-delete-book-body = “{ $title }” e o respetivo progresso de leitura serão removidos deste dispositivo.
library-delete-book-error = Não foi possível eliminar o livro: { $error }
library-delete-book-title = Eliminar livro?
library-delete-books-with-progress =
    { $count ->
        [one] 1 livro e o seu progresso de leitura
       *[other] { $count } livros e o seu progresso de leitura
    }
library-delete-folder-body = “{ $name }” e todo o seu conteúdo serão removidos deste dispositivo: { $items }.
library-delete-folder-empty =
    { $count ->
        [0] A pasta vazia “{ $name }” será removida deste dispositivo.
        [1] “{ $name }” e a pasta vazia no seu interior serão removidas deste dispositivo.
       *[other] “{ $name }” e as { $count } pastas vazias no seu interior serão removidas deste dispositivo.
    }
library-delete-folder-partial = { $error }. Removido antes de parar: { $books }.
library-delete-folder-title = Eliminar pasta?
library-delete-selection-body = Será removido deste dispositivo: { $items }.
library-delete-selection-title = Eliminar seleção?
library-delete-selection-with-folders = A seleção e todo o conteúdo das respetivas pastas serão removidos deste dispositivo: { $items }.
library-deleted-book-keep-sidecar = “{ $name }” eliminado, mas não foi possível remover os dados KOReader
library-deleted-items = Eliminado: { $items }
library-deleted-items-sidecars = Eliminado: { $items } (mantidos dados KOReader de { $books })
library-deleted-name = “{ $name }” eliminado
library-deleted-partial-header = Eliminados { $deleted } de { $total }:
library-deleted-sidecars-stayed = Eliminados, mas os dados KOReader permaneceram:
library-deleting = A eliminar…
library-deleting-items = A eliminar { $items }…
library-deletion-incomplete-title = Eliminação incompleta
library-empty = Vazio
library-empty-books = Ainda sem livros
library-empty-folder = Esta pasta está vazia
library-empty-genres = Sem géneros. Vêm das etiquetas dos livros (EPUB, Calibre, Markdown).
library-empty-group = Este grupo está vazio
library-empty-series = Sem séries. Vêm dos metadados EPUB, FB2 e calibre.
library-finding-books = A procurar livros
library-finding-books-ellipsis = A procurar livros…
library-folder-books-including-subfolders = { $books }, incluindo subpastas
library-folder-created = Pasta criada
library-folder-details-title = Detalhes da pasta
library-folder-name-placeholder = Nome da pasta
library-folder-path = Caminho da pasta
library-folder-renamed = Nome da pasta alterado
library-go-to-page = Ir para página
library-loading-states = A carregar estados de leitura…
library-mark-confirm-finished = Marcar terminado
library-mark-confirm-unfinished = Marcar por concluir
library-mark-folder-finished-body =
    { $count ->
        [one] Marcar 1 livro em “{ $name }” e subpastas como concluído? As posições de leitura são mantidas.
       *[other] Marcar { $count } livros em “{ $name }” e subpastas como concluídos? As posições de leitura são mantidas.
    }
library-mark-folder-finished-title = Marcar pasta como terminada?
library-mark-folder-finished-unknown-body = Marcar os livros em “{ $name }” e subpastas como concluídos? As posições de leitura são mantidas.
library-mark-folder-unfinished-body =
    { $count ->
        [one] Marcar 1 livro em “{ $name }” e subpastas como por concluir? Regressa ao ponto onde parou.
       *[other] Marcar { $count } livros em “{ $name }” e subpastas como por concluir? Regressam ao ponto onde parou.
    }
library-mark-folder-unfinished-title = Marcar pasta por terminar?
library-mark-folder-unfinished-unknown-body = Marcar os livros em “{ $name }” e subpastas como por concluir? Regressam ao ponto onde parou.
library-mark-group-finished-body =
    { $count ->
        [one] Marcar 1 livro em “{ $name }” como concluído? As posições de leitura são mantidas.
       *[other] Marcar { $count } livros em “{ $name }” como concluídos? As posições de leitura são mantidas.
    }
library-mark-group-finished-title = Marcar todos como terminados?
library-mark-group-finished-unknown-body = Marcar os livros em “{ $name }” como concluídos? As posições de leitura são mantidas.
library-mark-group-unfinished-body =
    { $count ->
        [one] Marcar 1 livro em “{ $name }” como por concluir? Regressa ao ponto onde parou.
       *[other] Marcar { $count } livros em “{ $name }” como por concluir? Regressam ao ponto onde parou.
    }
library-mark-group-unfinished-title = Marcar todos por terminar?
library-mark-group-unfinished-unknown-body = Marcar os livros em “{ $name }” como por concluir? Regressam ao ponto onde parou.
library-marked-dnf = Marcado como abandonado
library-marked-finished = Marcado como terminado
library-marked-group-finished = Marcado como concluído em “{ $name }”: { $books }
library-marked-group-partial = Não foi possível guardar o estado: { $error }. Marcado: { $books }.
library-marked-group-unfinished = Marcado como por concluir em “{ $name }”: { $books }
library-marked-unfinished = Marcado por terminar
library-marking-progress = A marcar “{ $name }”…
library-missing-folders-line1 =
    { $count ->
        [1] O Verso não encontra a pasta da biblioteca { $paths }. Pode ter sido renomeada, movida ou eliminada.
       *[other] O Verso não encontra as pastas da biblioteca { $paths }. Podem ter sido renomeadas, movidas ou eliminadas.
    }
library-missing-folders-line2 =
    { $count ->
        [1] Escolha novamente as pastas ou toque em Atualizar se já estiver disponível.
       *[other] Escolha novamente as pastas ou toque em Atualizar se já estiverem disponíveis.
    }
library-move-cancelled =
    { $skipped ->
        [0] Movidos { $moved } de { $total } · restantes mantidos
       *[other] Movidos { $moved } de { $total } · { $skipped } ignorados · restantes mantidos
    }
library-move-failed-header =
    { $skipped ->
        [0] Movidos { $moved } de { $total } antes de parar.
       *[other] Movidos { $moved } de { $total } ({ $skipped } ignorados) antes de parar.
    }
library-move-incomplete-title = Movimentação incompleta
library-move-partial-toast = Movidos { $moved } de { $total } antes de parar
library-moved-items =
    { $skipped ->
        [0] Movido: { $items }
       *[other] Movido: { $items } · { $skipped } ignorados
    }
library-new-folder-title = Nova pasta
library-no-books-found-in = Nenhum livro encontrado em { $paths }.
library-no-books-short = Sem livros
library-open-book-removed = O livro foi removido
library-open-state-unreadable = Não foi possível ler a posição guardada deste livro. Tente novamente dentro de instantes.
library-page-of = Página { $page } de { $pages }
library-paste-choose-dest = Escolha uma pasta de destino
library-paste-choose-other = Escolha outra pasta
library-paste-inside-moving = Não pode colar dentro da pasta movida
library-paste-or-cancel-first = Cole ou cancele primeiro
library-pin-limit = Só podem ser afixados até { $max } livros. Desafixe um primeiro.
library-pinned = Fixado no Início
library-removed-from-home = Removido do Início
library-rename-button = Mudar
library-rename-folder-title = Mudar nome da pasta
library-row-dnf = Aband.
library-save-choices-error = Não foi possível guardar a ordenação e vista: { $error }
library-save-nav-error = Não foi possível guardar a navegação da biblioteca: { $error }
library-save-status-error = Não foi possível guardar o estado do livro: { $error }
library-scanning = A analisar…
library-scope-author = Este autor
library-scope-folder = Esta pasta
library-scope-genre = Este género
library-scope-group = Este grupo
library-scope-series = Esta série
library-search-empty-scope = Sem livros aqui.
library-search-no-match = Nenhum livro encontrado. Tente outro título, autor ou ficheiro.
library-search-placeholder = Título, autor, série ou género
library-search-title = Busca
library-selection-changed = A seleção mudou; escolha novamente
library-selection-count =
    { $count ->
        [one] 1 selecionado
       *[other] { $count } selecionados
    }
library-selection-moving = A mover { $items }
library-selection-word = selecionados
library-starts-with = Começa por { $start }
library-synopsis-empty = Este livro não tem sinopse
library-synopsis-empty-sheet = Este livro não tem sinopse.
library-synopsis-error = Não foi possível ler a sinopse: { $error }
library-synopsis-title = Sinopse
library-title = Biblioteca
library-unpinned = Desafixado do Início
library-updated = Biblioteca atualizada
library-view-label = Vista
library-view-list = Lista
library-view-tiles = Grelha

## OPDS

opds-title = OPDS
opds-search-submit = Procurar
opds-search-placeholder = Procurar no catálogo
opds-retry = Tentar novamente
opds-next-page = Página seguinte
opds-next-page-sub = Carregar mais do servidor
opds-format-book = Livro
opds-status-waiting = Em espera
opds-status-downloaded = Transferido
opds-downloading = A transferir…
opds-downloading-pct = A transferir { $percent }%
opds-downloading-size = A transferir { $size }
opds-toast-no-format = Formato de livro não suportado
opds-toast-already-downloading = Já está a transferir
opds-toast-downloading = A transferir { $title }…
opds-toast-already-downloaded = Já transferido (prima sem soltar para transferir novamente)
opds-toast-downloaded = Transferido: { $title }
opds-toast-cancelled = Transferência cancelada
opds-toast-download-failed = Falha na transferência: { $error }
opds-note-connecting-wifi = A ligar ao Wi-Fi…
opds-note-loading = A carregar catálogo…
opds-note-settings-file = Ficheiro de definições: { $path }
opds-note-choose-catalog = Escolha um catálogo OPDS para navegar.
opds-note-tap-book = Toque num livro para transferir · Mantenha premido para detalhes.
opds-note-tap-category = Toque numa categoria ou use Procurar acima.
opds-empty-title = Sem catálogos OPDS configurados
opds-empty-help = Adicione uma secção "opds" ao ficheiro settings.json:
opds-loading = A carregar…
opds-empty-feed = Sem livros nem categorias neste catálogo.
opds-format-line = Formato: { $format }
opds-format-size-line = Formato: { $format } · { $size }
opds-sheet-close = Fechar
opds-sheet-download = Transferir
opds-sheet-download-again = Transferir novamente
opds-err-wifi-off = O Wi-Fi está desligado. Ligue-o para navegar no OPDS.
opds-err-connecting = O Wi-Fi ainda está a ligar. Tente dentro de instantes.
opds-err-no-connection = Não foi possível ligar ao Wi-Fi. Verifique se existe uma rede guardada ao alcance.
opds-err-invalid-url = URL de catálogo inválido: { $detail }
opds-err-timeout = O servidor demorou demasiado a responder.
opds-err-unreachable = Não foi possível contactar o servidor OPDS.
opds-err-tls = Não foi possível estabelecer ligação segura. Verifique a data e hora do dispositivo.
opds-err-auth = Autenticação falhou. Verifique utilizador e palavra-passe em settings.json.
opds-err-not-found = Não encontrado no servidor OPDS (HTTP 404).
opds-err-http = O servidor OPDS devolveu um erro (HTTP { $code }).
opds-err-too-large = A resposta do servidor era demasiado grande.
opds-err-insecure = O endereço OPDS não usa HTTPS.
opds-err-network = Erro de rede: { $detail }
opds-err-parse = Não foi possível ler o feed OPDS: { $detail }
opds-err-io = Não foi possível guardar o livro: { $detail }
opds-err-cancelled = Transferência cancelada.
opds-cat-grimmory = Catálogo Grimmory
opds-cat-all-books = Todos os livros
opds-cat-all-books-sub = Ver todos os livros disponíveis
opds-cat-recently-added = Adicionados recentemente
opds-cat-recently-added-books = Livros adicionados recentemente
opds-cat-libraries = Bibliotecas
opds-cat-libraries-sub = Ver livros por biblioteca
opds-cat-shelves = Estantes
opds-cat-shelves-sub = Ver as suas estantes pessoais
opds-cat-personal-shelf = Coleção de estante pessoal
opds-cat-favorites = Favoritos
opds-cat-magic-shelves = Estantes mágicas
opds-cat-magic-shelves-sub = Ver estantes dinâmicas
opds-cat-authors = Autores
opds-cat-authors-sub = Ver livros por autor
opds-cat-series = Séries
opds-cat-series-sub = Ver livros por série
opds-cat-surprise = Surpreende-me
opds-cat-surprise-sub = 25 livros aleatórios do catálogo
opds-cat-books-by = Livros de { $author }
opds-cat-books-in-series = Livros da série { $series }
