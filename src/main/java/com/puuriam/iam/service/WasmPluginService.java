package com.puuriam.iam.service;

import org.extism.Manifest;
import org.extism.Plugin;
import org.springframework.stereotype.Service;

import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.List;
import java.util.Map;

@Service
public class WasmPluginService {

    /**
     * Executes a WebAssembly connector.
     *
     * @param wasmPath     The file path to the .wasm module.
     * @param functionName The name of the exported function to call.
     * @param jsonPayload  The JSON payload to pass to the function.
     * @return The response from the WASM function as a String.
     */
    public String executeConnector(String wasmPath, String functionName, String jsonPayload) {
        Path path = Paths.get(wasmPath);

        String apiKey = System.getenv("AZURE_CLIENT_SECRET_"+ targetSystemId);
        String tenantId = System.getenv("AZURE_TENANT_ID_"+ targetSystemId);
        

        // Configure the manifest to load the WASM file and allow HTTP access
        Manifest manifest = new Manifest(path);
        
        manifest.setConfig(Map.of(
            "API_KEY", apiKey,
            "TENANT_ID", tenantId
        ));
        
        manifest.setAllowedHosts(List.of("*"));


        // Create the plugin with WASI enabled (true) to support system calls/network
        try (Plugin plugin = new Plugin(manifest, true)) {
            return plugin.call(functionName, jsonPayload);
        }
    }
}
