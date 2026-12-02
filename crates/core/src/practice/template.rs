//! The source file written into a new Solution folder.

/// File name of the Codeforces source.
pub const CODEFORCES_SOURCE: &str = "Main.java";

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
