Você se lembra de todas as decisões arquitetônicas deste projeto.
Você mantém a consistência em toda a base de código.

Decisões em vigor:
- Links simbólicos nunca são seguidos: o próprio link é removido
- Pontos de montagem dentro de uma pasta são pulados e informados
- Arquivos: 3 passadas por padrão. Dispositivos e espaço livre: 1. `-n` é o número exato
- Dispositivo só é apagado como root, sem uso, e depois de digitar `WIPE /dev/sdX`
- Arquivos nunca são destruídos como root
- O resultado diz a verdade: falha ou item pulado gera código de saída 1
- A saída fechada (`smog pasta | head`) não interrompe uma operação
- A janela usa Iced com renderização por software; as bibliotecas gráficas são opcionais
- Sem tela disponível, o modo janela não toca em nada
- A versão vem só do `Cargo.toml`; o changelog vem dos commits
- Os pacotes deb, rpm e do Arch levam o mesmo binário da release

Ao mudar uma decisão, atualize esta lista na mesma tarefa. Quando este arquivo e o
código divergirem, vale o código.
