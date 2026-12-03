plugins {
    id("com.android.application")
}

android {
    namespace = "dev.winedroid.canvasarcade"
    compileSdk = 36

    defaultConfig {
        applicationId = "dev.winedroid.canvasarcade"
        minSdk = 26
        targetSdk = 35
        versionCode = 1
        versionName = "1.0"
    }

    signingConfigs {
        create("release") {
            val storePath = providers.gradleProperty("winedroid.storeFile").orNull
            if (storePath != null) {
                storeFile = file(storePath)
                storePassword = providers.gradleProperty("winedroid.storePassword").get()
                keyAlias = providers.gradleProperty("winedroid.keyAlias").get()
                keyPassword = providers.gradleProperty("winedroid.keyPassword").get()
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            signingConfig = signingConfigs.getByName("release")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
}
