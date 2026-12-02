//! The source file written into a new Solution folder.

/// Fast input and output: `BufferedReader` with `StringTokenizer`, `PrintWriter`.
pub const CODEFORCES_JAVA: &str = r#"import java.io.*;
import java.util.*;

public class Main {
    static BufferedReader in = new BufferedReader(new InputStreamReader(System.in));
    static PrintWriter out = new PrintWriter(new BufferedWriter(new OutputStreamWriter(System.out)));
    static StringTokenizer tokens = new StringTokenizer("");

    static String next() throws IOException {
        while (!tokens.hasMoreTokens()) {
            tokens = new StringTokenizer(in.readLine());
        }
        return tokens.nextToken();
    }

    static int nextInt() throws IOException {
        return Integer.parseInt(next());
    }

    public static void main(String[] args) throws IOException {
        out.flush();
    }
}
"#;

/// The same fast I/O under the class name `Solution`, which HackerRank's Java
/// judge expects.
pub fn hackerrank_java() -> String {
    CODEFORCES_JAVA.replacen("public class Main", "public class Solution", 1)
}

#[cfg(test)]
mod tests {
    use super::{CODEFORCES_JAVA, hackerrank_java};

    #[test]
    fn the_hackerrank_template_is_solution_with_the_same_io() {
        let source = hackerrank_java();
        assert!(source.contains("public class Solution"));
        assert!(!source.contains("class Main"));
        assert_eq!(
            source.replace("Solution", "Main"),
            CODEFORCES_JAVA,
            "only the class name differs"
        );
    }
}
