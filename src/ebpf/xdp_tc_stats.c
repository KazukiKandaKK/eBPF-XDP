#include <linux/bpf.h>
#include <linux/if_ether.h>
#include <linux/ip.h>
#include <linux/pkt_cls.h>
#include <bpf/bpf_helpers.h>
#include <bpf/bpf_endian.h>

struct pair {
    __u32 src_ip;
    __u32 dst_ip;
};

struct stats {
    __u64 rx_packets;
    __u64 tx_packets;
    __u64 rx_bytes;
    __u64 tx_bytes;
};

struct {
    __uint(type, BPF_MAP_TYPE_HASH);
    __type(key, struct pair);
    __type(value, struct stats);
    __uint(max_entries, 1024);
    __uint(pinning, LIBBPF_PIN_BY_NAME);
} traffic_map SEC(".maps");

static __always_inline int parse_and_update(void *data, void *data_end, int is_rx) {
    struct ethhdr *eth = data;
    struct iphdr *ip;
    struct pair key = {0};
    struct stats *stats_ptr, new_stats = {0};
    __u64 packet_size;
    
    if (eth + 1 > data_end)
        return 0;
    
    if (eth->h_proto != bpf_htons(ETH_P_IP))
        return 0;
    
    ip = (struct iphdr *)(eth + 1);
    if (ip + 1 > data_end)
        return 0;
    
    packet_size = data_end - data;
    
    // Create consistent key regardless of direction
    if (is_rx) {
        key.src_ip = ip->saddr;
        key.dst_ip = ip->daddr;
    } else {
        key.src_ip = ip->daddr;
        key.dst_ip = ip->saddr;
    }
    
    stats_ptr = bpf_map_lookup_elem(&traffic_map, &key);
    if (stats_ptr) {
        if (is_rx) {
            stats_ptr->rx_packets++;
            stats_ptr->rx_bytes += packet_size;
        } else {
            stats_ptr->tx_packets++;
            stats_ptr->tx_bytes += packet_size;
        }
    } else {
        if (is_rx) {
            new_stats.rx_packets = 1;
            new_stats.rx_bytes = packet_size;
        } else {
            new_stats.tx_packets = 1;
            new_stats.tx_bytes = packet_size;
        }
        bpf_map_update_elem(&traffic_map, &key, &new_stats, BPF_NOEXIST);
    }
    
    return 1;
}

SEC("xdp")
int xdp_stats_tracker(struct xdp_md *ctx) {
    void *data_end = (void *)(long)ctx->data_end;
    void *data = (void *)(long)ctx->data;
    
    parse_and_update(data, data_end, 1); // RX
    
    return XDP_PASS;
}

SEC("tc")
int tc_stats_tracker(struct __sk_buff *skb) {
    void *data_end = (void *)(long)skb->data_end;
    void *data = (void *)(long)skb->data;
    
    parse_and_update(data, data_end, 0); // TX
    
    return TC_ACT_OK;
}

char _license[] SEC("license") = "GPL";