package com.puuriam.iam.controller;

import com.fasterxml.jackson.databind.ObjectMapper;
import com.puuriam.iam.dto.ProvisioningRequest;
import com.puuriam.iam.service.WasmPluginService;
import lombok.RequiredArgsConstructor;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

import java.nio.file.Path;
import java.nio.file.Paths;
import java.util.Map;

@RestController
@RequestMapping("/api/v1")
@RequiredArgsConstructor
public class ProvisioningController {

    private final WasmPluginService wasmPluginService;
    private final ObjectMapper objectMapper;

    // In a real scenario, this would be configured externally
    private static final String PLUGIN_DIR = "plugins"; 

    @PostMapping("/provision")
    public ResponseEntity<String> provisionUser(@RequestBody ProvisioningRequest request) {
        try {
            String wasmFileName = mapTargetToWasm(request.getTargetSystem());
            Path wasmPath = Paths.get(PLUGIN_DIR, wasmFileName);
            
            // Ensure plugin directory exists or use absolute path if needed.
            // For now assuming relative path to execution root or absolute if provided.
            
            // Convert user data to JSON string for the WASM function
            String jsonPayload = objectMapper.writeValueAsString(request.getUserData());

            String result = wasmPluginService.executeConnector(
                wasmPath.toString(),
                "provision_user", 
                jsonPayload
            );

            return ResponseEntity.ok(result);

        } catch (IllegalArgumentException e) {
             return ResponseEntity.badRequest().body(e.getMessage());
        } catch (Exception e) {
            return ResponseEntity.internalServerError().body("Error executing provisioning connector: " + e.getMessage());
        }
    }

    private String mapTargetToWasm(String targetSystem) {
        // Simple mapping logic
        if ("entra-id".equalsIgnoreCase(targetSystem)) {
            // Using the path where we compiled the rust code, or expected deployment location
            // For this environment, we point to the compiled artifact directly if running locally,
            // or a 'plugins' folder for production structure.
            // Let's assume a 'plugins' folder strategy for clean separation, 
            // but the user might need to move the file there.
            return "connector_entra_id.wasm";
        }
        throw new IllegalArgumentException("Unsupported target system: " + targetSystem);
    }
}
