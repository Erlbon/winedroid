pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
    }
}

rootProject.name = "winedroid-test-apps"
include(":xml-kitchensink")
include(":compose-kitchensink")
include(":canvas-arcade")
include(":gles2-quad")
include(":gles1-cube")
