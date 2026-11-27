-keep class id.mashmaulana.cbtguard.RustBridge { *; }
-keep interface id.mashmaulana.cbtguard.RustEventListener { *; }
-keepclassmembers class * implements id.mashmaulana.cbtguard.RustEventListener {
    public void onRustEvent(java.lang.String);
}
