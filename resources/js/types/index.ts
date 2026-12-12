export interface User {
    id: number;
    name: string;
    email: string;
    email_verified_at: string | null;
    created_at: string;
    updated_at: string;
}

export interface BreadcrumbItem {
    title: string;
    href?: string;
}

export interface NavItem {
    title: string;
    href: string;
}

export interface PaginationLink {
    url: string | null;
    label: string;
    active: boolean;
}

export interface Paginated<T> {
    data: T[];
    links: PaginationLink[];
    current_page: number;
    last_page: number;
    per_page: number;
    from: number | null;
    to: number | null;
    total: number;
}

export type ApplicationStatusKey = 'pending' | 'processing' | 'approved' | 'rejected';

export interface ApplicationItem {
    id: number;
    country_id: number;
    company: string;
    position: string;
    currency: string | null;
    salary: number | null;
    salary_type: number;
    job_type: number;
    status: ApplicationStatusKey;
    status_label: string;
    pending: boolean;
    processing: boolean;
    approved: boolean;
    rejected: boolean;
    link: string;
    applied_at: string;
}

export interface SharedProps {
    name: string;
    auth: {
        user: User | null;
    };
    status?: string | null;
    [key: string]: unknown;
}
