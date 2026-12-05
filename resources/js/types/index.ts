import type { PageProps } from '@inertiajs/core';

export interface User {
    id: number;
    name: string;
    email: string;
    is_admin: boolean;
    has_seen_tutorial: boolean;
    created_at: string;
    updated_at: string;
}

export type GiftStatus = 'available' | 'purchased' | 'received';
export type GiftCondition = 'neuf' | 'occasion';

export interface Gift {
    id: number;
    user_id: number;
    name: string;
    description: string | null;
    url: string | null;
    condition: GiftCondition | null;
    price: string | null;
    desire_level: number;
    status: GiftStatus;
    purchased_by: number | null;
    purchased_at: string | null;
    received_at: string | null;
    created_at: string;
    updated_at: string;
    purchaser?: User | null;
    conversation?: { id: number } | null;
}

export interface ChatMessage {
    id: number;
    body: string;
    from_me: boolean;
    sender_name: string;
    status: 'sent' | 'read';
    created_at: string;
}

export interface Member extends User {
    gifts: Gift[];
}

export interface SharedProps extends PageProps {
    name: string;
    subtitle: string | null;
    app_version: string;
    auth: { user: User | null };
}
