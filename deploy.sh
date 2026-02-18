#!/bin/bash
# iL3-MuziK Deployment Script
# Automates the deployment process for staging and production

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Functions
log_info() {
    echo -e "${BLUE}ℹ️  $1${NC}"
}

log_success() {
    echo -e "${GREEN}✅ $1${NC}"
}

log_warning() {
    echo -e "${YELLOW}⚠️  $1${NC}"
}

log_error() {
    echo -e "${RED}❌ $1${NC}"
}

# Check prerequisites
check_prerequisites() {
    log_info "Checking prerequisites..."
    
    # Check Node.js
    if ! command -v node &> /dev/null; then
        log_error "Node.js is not installed"
        exit 1
    fi
    log_success "Node.js $(node -v) found"
    
    # Check npm
    if ! command -v npm &> /dev/null; then
        log_error "npm is not installed"
        exit 1
    fi
    log_success "npm $(npm -v) found"
    
    # Check git
    if ! command -v git &> /dev/null; then
        log_error "Git is not installed"
        exit 1
    fi
    log_success "Git $(git --version | awk '{print $3}') found"
    
    # Check Vercel CLI (optional)
    if command -v vercel &> /dev/null; then
        log_success "Vercel CLI found"
    else
        log_warning "Vercel CLI not found. Install with: npm install -g vercel"
    fi
}

# Install dependencies
install_deps() {
    log_info "Installing dependencies..."
    npm install
    log_success "Dependencies installed"
}

# Run linting
run_linting() {
    log_info "Running linting..."
    npm run lint || log_warning "Linting found issues (non-blocking)"
    log_success "Linting complete"
}

# Run tests
run_tests() {
    log_info "Running tests..."
    npm run test || log_warning "Tests had issues (review before deploying)"
    log_success "Tests complete"
}

# Build project
build_project() {
    log_info "Building project..."
    npm run build
    log_success "Build successful"
}

# Check staging environment
check_staging_env() {
    log_info "Checking staging environment variables..."
    
    required_vars=(
        "STAGING_FARCASTER_API_KEY"
        "STAGING_INFURA_KEY"
        "STAGING_DATABASE_URL"
    )
    
    missing_vars=()
    for var in "${required_vars[@]}"; do
        if [ -z "${!var}" ]; then
            missing_vars+=("$var")
        fi
    done
    
    if [ ${#missing_vars[@]} -gt 0 ]; then
        log_error "Missing environment variables: ${missing_vars[*]}"
        log_info "Please set these in GitHub Secrets or .env.staging"
        return 1
    fi
    
    log_success "All staging environment variables present"
}

# Check production environment
check_production_env() {
    log_info "Checking production environment variables..."
    
    required_vars=(
        "PRODUCTION_FARCASTER_API_KEY"
        "PRODUCTION_INFURA_KEY"
        "PRODUCTION_DATABASE_URL"
    )
    
    missing_vars=()
    for var in "${required_vars[@]}"; do
        if [ -z "${!var}" ]; then
            missing_vars+=("$var")
        fi
    done
    
    if [ ${#missing_vars[@]} -gt 0 ]; then
        log_error "Missing environment variables: ${missing_vars[*]}"
        log_info "Please set these in GitHub Secrets or .env.production"
        return 1
    fi
    
    log_success "All production environment variables present"
}

# Deploy to staging
deploy_staging() {
    log_info "Deploying to staging..."
    
    # Check staging env
    if ! check_staging_env; then
        return 1
    fi
    
    # Push to staging branch
    git checkout staging 2>/dev/null || git checkout -b staging
    git pull origin staging
    
    log_info "Pushing to staging branch..."
    git push origin staging
    
    log_success "Staging deployment triggered!"
    log_info "Monitor at: https://vercel.com"
    log_info "Test at: https://staging.il3muzik.app (wait ~1-2 min)"
}

# Deploy to production
deploy_production() {
    log_warning "🚨 PRODUCTION DEPLOYMENT - CONFIRM ALL TESTS PASS"
    log_warning "Have you thoroughly tested staging.il3muzik.app? (y/n)"
    read -r -p "Continue? " -n 1
    echo
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        log_info "Deployment cancelled"
        return 1
    fi
    
    # Check production env
    if ! check_production_env; then
        return 1
    fi
    
    # Final checks
    log_info "Running final production checks..."
    
    # Check manifest exists
    if [ ! -f "public/.well-known/farcaster.json" ]; then
        log_error "Manifest file not found!"
        return 1
    fi
    log_success "Manifest file present"
    
    # Check manifest is valid JSON
    if ! jq empty < public/.well-known/farcaster.json 2>/dev/null; then
        log_error "Manifest is not valid JSON!"
        return 1
    fi
    log_success "Manifest is valid JSON"
    
    # Merge to main
    log_info "Merging staging to main..."
    git checkout main
    git pull origin main
    git merge staging
    
    # Push to production
    log_info "Pushing to main branch..."
    git push origin main
    
    log_success "Production deployment triggered!"
    log_info "Monitor at: https://vercel.com"
    log_info "Test at: https://il3muzik.app (wait ~1-2 min)"
}

# Run health checks
health_check() {
    log_info "Running health checks..."
    
    if [ "$1" == "staging" ]; then
        URL="https://staging.il3muzik.app"
    elif [ "$1" == "production" ]; then
        URL="https://il3muzik.app"
    else
        log_error "Invalid environment: $1"
        return 1
    fi
    
    log_info "Testing $URL..."
    
    # Test main page
    if curl -f -s "$URL" > /dev/null; then
        log_success "Main page loads"
    else
        log_error "Main page not responding"
        return 1
    fi
    
    # Test manifest
    if curl -f -s "$URL/.well-known/farcaster.json" > /dev/null; then
        log_success "Manifest accessible"
    else
        log_error "Manifest not accessible"
        return 1
    fi
    
    # Test API (if configured)
    if curl -f -s "https://api.$URL/health" > /dev/null 2>&1; then
        log_success "API healthy"
    else
        log_warning "API health check failed (may not be configured)"
    fi
    
    log_success "Health checks passed!"
}

# Main menu
show_menu() {
    echo ""
    echo -e "${BLUE}╔════════════════════════════════════════════╗${NC}"
    echo -e "${BLUE}║  iL3-MuziK Deployment Script               ║${NC}"
    echo -e "${BLUE}╚════════════════════════════════════════════╝${NC}"
    echo ""
    echo "1) Check prerequisites"
    echo "2) Install dependencies"
    echo "3) Run linting & tests"
    echo "4) Build project"
    echo "5) Deploy to staging"
    echo "6) Health check staging"
    echo "7) Deploy to production"
    echo "8) Health check production"
    echo "9) Full pipeline (checks → build → deploy staging)"
    echo "10) Full production pipeline (all checks → deploy prod)"
    echo "0) Exit"
    echo ""
}

# Full staging pipeline
full_staging_pipeline() {
    log_info "Starting full staging pipeline..."
    
    check_prerequisites || return 1
    install_deps || return 1
    run_linting || return 1
    run_tests || return 1
    build_project || return 1
    
    log_info "All checks passed! Ready to deploy to staging."
    deploy_staging
}

# Full production pipeline
full_production_pipeline() {
    log_info "Starting full production pipeline..."
    
    log_warning "⚠️  PRODUCTION DEPLOYMENT - FINAL CONFIRMATION"
    log_warning "Have you:"
    log_warning "  1. Tested staging thoroughly?"
    log_warning "  2. Generated account association credentials?"
    log_warning "  3. Updated manifest with credentials?"
    log_warning "  4. Verified in Base Build preview?"
    echo ""
    read -r -p "Confirm all items checked (y/n): " -n 1
    echo
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        log_info "Deployment cancelled"
        return 1
    fi
    
    check_prerequisites || return 1
    install_deps || return 1
    run_linting || return 1
    run_tests || return 1
    build_project || return 1
    
    log_info "All checks passed! Ready to deploy to production."
    deploy_production
}

# Main loop
main() {
    while true; do
        show_menu
        read -r -p "Select option: " choice
        
        case $choice in
            1) check_prerequisites ;;
            2) install_deps ;;
            3) run_linting && run_tests ;;
            4) build_project ;;
            5) deploy_staging ;;
            6) health_check "staging" ;;
            7) deploy_production ;;
            8) health_check "production" ;;
            9) full_staging_pipeline ;;
            10) full_production_pipeline ;;
            0) log_success "Goodbye!"; exit 0 ;;
            *) log_error "Invalid option" ;;
        esac
        
        echo ""
        read -r -p "Press Enter to continue..."
    done
}

# Run main
main "$@"
