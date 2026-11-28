//! Java 脚手架：内置 Gradle（Kotlin DSL）或 Maven 模板。

use crate::config::JavaPm;
use crate::exec::GeneratedFile;
use crate::lang::Language;
use crate::scaffold::{ProjectCtx, Scaffolder};

pub struct Java {
    pm: JavaPm,
}

impl Java {
    pub fn new(pm: JavaPm) -> Self {
        Self { pm }
    }
}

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

const POM_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<project xmlns="http://maven.apache.org/POM/4.0.0"
         xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
         xsi:schemaLocation="http://maven.apache.org/POM/4.0.0 https://maven.apache.org/xsd/maven-4.0.0.xsd">
    <modelVersion>4.0.0</modelVersion>

    <groupId>__PACKAGE__</groupId>
    <artifactId>__PACKAGE__</artifactId>
    <version>0.1.0</version>

    <properties>
        <maven.compiler.release>17</maven.compiler.release>
        <project.build.sourceEncoding>UTF-8</project.build.sourceEncoding>
    </properties>

    <dependencies>
        <dependency>
            <groupId>org.junit.jupiter</groupId>
            <artifactId>junit-jupiter</artifactId>
            <version>5.11.4</version>
            <scope>test</scope>
        </dependency>
    </dependencies>

    <build>
        <plugins>
            <plugin>
                <groupId>org.apache.maven.plugins</groupId>
                <artifactId>maven-compiler-plugin</artifactId>
                <version>3.13.0</version>
            </plugin>
            <plugin>
                <groupId>org.apache.maven.plugins</groupId>
                <artifactId>maven-surefire-plugin</artifactId>
                <version>3.5.2</version>
            </plugin>
            <plugin>
                <groupId>org.codehaus.mojo</groupId>
                <artifactId>exec-maven-plugin</artifactId>
                <version>3.5.0</version>
                <configuration>
                    <mainClass>__MAIN_CLASS__</mainClass>
                </configuration>
            </plugin>
        </plugins>
    </build>
</project>
"#;

const MAIN_JAVA: &str = r#"package __PACKAGE__;

public class Main {
    public static void main(String[] args) {
        System.out.println("Hello from __PACKAGE__!");
    }
}
"#;

fn main_java_file(package: &str) -> GeneratedFile {
    GeneratedFile::new(
        format!("src/main/java/{}/Main.java", package.replace('.', "/")),
        MAIN_JAVA.replace("__PACKAGE__", package),
    )
}

impl Scaffolder for Java {
    fn language(&self) -> Language {
        Language::Java
    }

    fn package_manager(&self) -> Option<&'static str> {
        Some(self.pm.label())
    }

    fn files(&self, ctx: &ProjectCtx) -> Vec<GeneratedFile> {
        let package = ctx.java_package();
        let main_class = format!("{package}.Main");

        match self.pm {
            JavaPm::Gradle => vec![
                GeneratedFile::new(
                    "settings.gradle.kts",
                    SETTINGS_GRADLE.replace("__PROJECT_NAME__", &ctx.snake()),
                ),
                GeneratedFile::new(
                    "build.gradle.kts",
                    BUILD_GRADLE.replace("__MAIN_CLASS__", &main_class),
                ),
                main_java_file(&package),
            ],
            JavaPm::Maven => vec![
                GeneratedFile::new(
                    "pom.xml",
                    POM_XML
                        .replace("__PACKAGE__", &package)
                        .replace("__MAIN_CLASS__", &main_class),
                ),
                main_java_file(&package),
            ],
        }
    }

    fn gitignore(&self) -> &'static [&'static str] {
        match self.pm {
            JavaPm::Gradle => &[".gradle/", "build/", "out/", "*.class"],
            JavaPm::Maven => &["target/", "*.class"],
        }
    }

    fn next_steps(&self, _ctx: &ProjectCtx) -> Vec<String> {
        match self.pm {
            JavaPm::Gradle => vec!["gradle run".to_string(), "gradle build".to_string()],
            JavaPm::Maven => vec![
                "mvn compile exec:java".to_string(),
                "mvn package".to_string(),
            ],
        }
    }
}
