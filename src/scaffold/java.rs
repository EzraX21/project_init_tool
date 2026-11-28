//! Java 脚手架：内置 Gradle（Kotlin DSL）模板。

use crate::exec::GeneratedFile;
use crate::lang::Language;
use crate::scaffold::{ProjectCtx, Scaffolder};

pub struct Java;

const SETTINGS_GRADLE: &str = r#"rootProject.name = "__PROJECT_NAME__"
"#;

const BUILD_GRADLE: &str = r#"plugins {
    application
}

repositories {
    mavenCentral()
}

tasks.withType<JavaCompile> {
    options.release.set(17)
}

application {
    mainClass.set("__MAIN_CLASS__")
}

dependencies {
    testImplementation(platform("org.junit:junit-bom:5.11.4"))
    testImplementation("org.junit.jupiter:junit-jupiter")
    testRuntimeOnly("org.junit.platform:junit-platform-launcher")
}

tasks.test {
    useJUnitPlatform()
}
"#;

const MAIN_JAVA: &str = r#"package __PACKAGE__;

public class Main {
    public static void main(String[] args) {
        System.out.println("Hello from __PACKAGE__!");
    }
}
"#;

impl Scaffolder for Java {
    fn language(&self) -> Language {
        Language::Java
    }

    fn files(&self, ctx: &ProjectCtx) -> Vec<GeneratedFile> {
        let package = ctx.java_package();
        let main_class = format!("{package}.Main");

        vec![
            GeneratedFile::new(
                "settings.gradle.kts",
                SETTINGS_GRADLE.replace("__PROJECT_NAME__", &ctx.snake()),
            ),
            GeneratedFile::new(
                "build.gradle.kts",
                BUILD_GRADLE.replace("__MAIN_CLASS__", &main_class),
            ),
            GeneratedFile::new(
                format!("src/main/java/{}/Main.java", package.replace('.', "/")),
                MAIN_JAVA.replace("__PACKAGE__", &package),
            ),
        ]
    }

    fn gitignore(&self) -> &'static [&'static str] {
        &[".gradle/", "build/", "out/", "*.class"]
    }

    fn next_steps(&self, _ctx: &ProjectCtx) -> Vec<String> {
        vec!["gradle run".to_string(), "gradle build".to_string()]
    }
}
