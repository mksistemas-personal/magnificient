# Infraestrutura de Mensagens (crates/messaging)

```mermaid
classDiagram
    class MessageHandler~E~ {
        <<trait>>
        +handle(event E, metadata MessageMetadata) Result~()~
    }

    class MessageConsumerRegistry {
        -RmqClient client
        -HashMap~HandlerKey, Arc~dyn ErasedMessageHandler~~ handlers
        -Vec~Consumer~ consumers
        +new(client) Self
        +register(event_type, version, handler) Result~()~
        +start(queue)
        +shutdown()
    }

    class HandlerKey {
        +String event_type
        +i32 version
    }

    class MessageMetadata {
        +String event_type
        +i32 version
        +Option~String~ message_id
        +Option~String~ source
        +Option~String~ tenant
        +require_tenant() Result~str~
    }

    class MessageHandlerError {
        +String message
        +FailureStrategy strategy
        +retryable(msg) Self
        +permanent(msg) Self
    }

    class FailureStrategy {
        <<enumeration>>
        Retry
        Discard
    }

    class RabbitMqPublisher {
        +publish(exchange, event, metadata)
    }

    class ClientEventHandler {
        -AppState app_state
        +handle_add_client(event, metadata)
        +handle_delete_client(event, metadata)
    }

    class OrganizationEventHandler {
        -AppState state
        +handler_delete_client_organization(event, metadata)
    }

    MessageHandler <|.. ClientEventHandler : implementa
    MessageHandler <|.. OrganizationEventHandler : implementa
    MessageConsumerRegistry --> HandlerKey : indexa por
    MessageConsumerRegistry --> MessageHandler : despacha para
    MessageHandlerError --> FailureStrategy
    MessageConsumerRegistry ..> RabbitMqPublisher : independente (produtor separado)
```
