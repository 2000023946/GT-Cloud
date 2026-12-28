import { NetworkDirection } from "./network_direction.js";

export interface NetworkRule {
    protocol: string;
    port: number;
    direction: NetworkDirection;
}