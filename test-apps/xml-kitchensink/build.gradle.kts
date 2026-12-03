plugins {
    id("com.android.application")
}

android {
    namespace = "dev.winedroid.xmlkitchensink"
    compileSdk = 36

    defaultConfig {
        applicationId = "dev.winedroid.xmlkitchensink"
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
    implementation("androidx.appcompat:appcompat:1.7.0")
    implementation("androidx.constraintlayout:constraintlayout:2.2.1")
    implementation("androidx.recyclerview:recyclerview:1.4.0")
    implementation("androidx.fragment:fragment:1.8.6")
}
