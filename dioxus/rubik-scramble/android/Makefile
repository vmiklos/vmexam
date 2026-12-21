ANDROID_HOME ?= $(HOME)/Android/Sdk
ADB ?= $(ANDROID_HOME)/platform-tools/adb
export ANDROID_HOME

.PHONY: build install

build:
	cd .. && rm -rf target/dx/rubik-scramble/release/web/public/
	cd .. && dx build --release --platform web --base-path /
	rm -rf app/src/main/assets
	mkdir -p app/src/main/assets
	cp -r ../target/dx/rubik-scramble/release/web/public/* app/src/main/assets/
	./gradlew assembleDebug

install:
	$(ADB) install -r app/build/outputs/apk/debug/app-debug.apk

publish:
	scp app/build/outputs/apk/debug/app-debug.apk wilson:share/pages/rubik-scramble/android.apk
