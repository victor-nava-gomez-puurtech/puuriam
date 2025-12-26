package com.puuriam.iam.dto;

import jakarta.validation.constraints.NotBlank;
import jakarta.validation.constraints.NotNull;
import lombok.Data;
import java.util.Map;

@Data
public class ProvisioningRequest {
    @NotBlank(message = "Target system is required")
    private String targetSystem;

    @NotNull(message = "User data is required")
    private Map<String, Object> userData;
}
