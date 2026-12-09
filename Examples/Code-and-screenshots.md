# A page for learning

Write a thought, paste a screenshot, and turn a selected snippet into code.

```javascript
const greet = (name) => `Bonjour ${name}`;
```

```typescript
interface Phrase { french: string; meaning: string }
const phrase: Phrase = { french: "Bonjour", meaning: "Hello" };
```

```java
public class Greeting {
    public static void main(String[] args) {
        System.out.println("Bonjour");
    }
}
```

```kotlin
data class Phrase(val french: String, val meaning: String)
fun greet(name: String): String = "Bonjour $name"
```

```json
{ "french": "Bonsoir", "meaning": "Good evening" }
```

```bash
curl \
  -X POST 'https://example.test/phrases' \
  -H 'Content-Type: application/json' \
  -d '{"french":"Bonjour"}'
```
