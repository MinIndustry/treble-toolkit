import { createRouter, createWebHistory } from "vue-router";
import SampleAnalysis from "../pages/SampleAnalysis.vue";
import Graph from "../pages/Graph.vue";
import Settings from "../pages/Settings.vue";
import Live from "../pages/Live.vue";

const router = createRouter({
    history: createWebHistory(),
    routes: [
        {
            path: "/",
            name: "analyzer",
            component: SampleAnalysis,
        },
        {
            path: "/graph",
            name: "graph",
            component: Graph,
        },
        {
            path: "/live",
            name: "live",
            component: Live,
        },
        {
            path: "/settings",
            name: "settings",
            component: Settings,
        },
    ],
});

export default router;